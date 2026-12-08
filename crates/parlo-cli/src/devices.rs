// SPDX-License-Identifier: AGPL-3.0-only
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::registry::SynthSpec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    Cuda,
    Rocm,
    Vulkan,
    Metal,
    Cpu,
}

impl Family {
    pub fn id(self) -> &'static str {
        match self {
            Self::Cuda => "cuda",
            Self::Rocm => "rocm",
            Self::Vulkan => "vulkan",
            Self::Metal => "metal",
            Self::Cpu => "cpu",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accelerator {
    pub family: Family,
    pub name: String,
    pub memory_bytes: u64,
    pub usable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub accelerators: Vec<Accelerator>,
    pub cores: usize,
    pub memory_bytes: u64,
}

impl Report {
    pub fn best_memory_mb(&self) -> Option<u32> {
        self.accelerators
            .iter()
            .filter(|card| card.usable && card.memory_bytes > 0)
            .map(|card| (card.memory_bytes / (1024 * 1024)) as u32)
            .max()
    }

    pub fn available(&self, family: Family) -> u64 {
        match family {
            Family::Cpu => self.memory_bytes,
            other => self
                .accelerators
                .iter()
                .find(|card| card.usable && card.family == other)
                .map(|card| card.memory_bytes)
                .unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub family: Family,
    pub reason: String,
}

fn family_from_id(id: &str) -> Option<Family> {
    match id.trim().to_ascii_lowercase().as_str() {
        "cuda" => Some(Family::Cuda),
        "rocm" => Some(Family::Rocm),
        "vulkan" => Some(Family::Vulkan),
        "metal" | "mps" => Some(Family::Metal),
        "cpu" => Some(Family::Cpu),
        _ => None,
    }
}

fn family_from_name(name: &str) -> Option<Family> {
    let name = name.to_ascii_lowercase();
    if ["nvidia", "geforce", "quadro", "tesla", "rtx"]
        .iter()
        .any(|marker| name.contains(marker))
    {
        Some(Family::Cuda)
    } else if ["amd", "radeon", "ati ", "advanced micro devices"]
        .iter()
        .any(|marker| name.contains(marker))
    {
        Some(Family::Rocm)
    } else if ["intel", "arc ", "iris", "uhd graphics"]
        .iter()
        .any(|marker| name.contains(marker))
    {
        Some(Family::Vulkan)
    } else if name.contains("apple") {
        Some(Family::Metal)
    } else {
        None
    }
}

pub fn memory_label(bytes: u64) -> String {
    if bytes == 0 {
        return "memory not reported".to_string();
    }
    let gb = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    format!("{gb:.1} GB")
}

fn run(command: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(command).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

const CACHE_SECONDS: u64 = 30;

static CACHED: OnceLock<Mutex<Option<(Instant, Report)>>> = OnceLock::new();

fn within_window(at: Instant, now: Instant) -> bool {
    now.duration_since(at) < Duration::from_secs(CACHE_SECONDS)
}

pub fn detect() -> Report {
    let cache = CACHED.get_or_init(|| Mutex::new(None));
    let now = Instant::now();
    if let Ok(guard) = cache.lock() {
        if let Some((at, report)) = guard.as_ref() {
            if within_window(*at, now) {
                return report.clone();
            }
        }
    }
    let report = detect_now();
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((now, report.clone()));
    }
    report
}

fn detect_now() -> Report {
    let mut accelerators = parse_nvidia(
        &run(
            "nvidia-smi",
            &[
                "--query-gpu=name,memory.total",
                "--format=csv,noheader,nounits",
            ],
        )
        .unwrap_or_default(),
    );
    accelerators.extend(parse_rocm(
        &run("rocm-smi", &["--showmeminfo", "vram", "--csv"]).unwrap_or_default(),
    ));
    accelerators.extend(platform_cards());
    deduplicate(&mut accelerators);
    if accelerators.iter().all(|card| !card.usable) && vulkan_present() {
        accelerators.push(Accelerator {
            family: Family::Vulkan,
            name: "the Vulkan loader".to_string(),
            memory_bytes: 0,
            usable: false,
        });
    }
    Report {
        accelerators,
        cores: crate::engines::detect_cores(),
        memory_bytes: system_memory_bytes(),
    }
}

fn parse_nvidia(text: &str) -> Vec<Accelerator> {
    text.lines()
        .filter_map(|line| {
            let (name, memory) = line.split_once(',')?;
            let name = name.trim();
            if name.is_empty() {
                return None;
            }
            let mib: u64 = memory.trim().parse().ok()?;
            Some(Accelerator {
                family: Family::Cuda,
                name: name.to_string(),
                memory_bytes: mib * 1024 * 1024,
                usable: true,
            })
        })
        .collect()
}

fn parse_rocm(text: &str) -> Vec<Accelerator> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split(',').map(str::trim);
            let card = fields.next()?;
            if !card.starts_with("card") {
                return None;
            }
            let memory = fields
                .filter_map(|field| field.parse::<u64>().ok())
                .find(|bytes| *bytes >= 1_000_000)?;
            Some(Accelerator {
                family: Family::Rocm,
                name: format!("the ROCm device {card}"),
                memory_bytes: memory,
                usable: true,
            })
        })
        .collect()
}

fn parse_controllers(text: &str) -> Vec<Accelerator> {
    text.lines()
        .filter_map(|line| {
            let (name, memory) = line.trim().split_once('|')?;
            let name = name.trim();
            if name.is_empty() {
                return None;
            }
            Some(Accelerator {
                family: family_from_name(name)?,
                name: name.to_string(),
                memory_bytes: memory.trim().parse().unwrap_or(0),
                usable: false,
            })
        })
        .collect()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn parse_lspci(text: &str) -> Vec<Accelerator> {
    text.lines()
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower.contains("vga compatible controller")
                || lower.contains("3d controller")
                || lower.contains("display controller")
        })
        .filter_map(|line| {
            let name = line.split_once(": ").map(|(_, rest)| rest).unwrap_or(line);
            Some(Accelerator {
                family: family_from_name(name)?,
                name: name.trim().to_string(),
                memory_bytes: 0,
                usable: false,
            })
        })
        .collect()
}

fn deduplicate(accelerators: &mut Vec<Accelerator>) {
    let mut kept: Vec<Accelerator> = Vec::new();
    for card in accelerators.drain(..) {
        let known = kept.iter().any(|other| {
            other.family == card.family
                && (other.name == card.name
                    || other.name.contains(&card.name)
                    || card.name.contains(&other.name))
        });
        if !known {
            kept.push(card);
        }
    }
    *accelerators = kept;
}

#[cfg(windows)]
fn platform_cards() -> Vec<Accelerator> {
    parse_controllers(
        &run(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "Get-CimInstance Win32_VideoController | ForEach-Object { \"$($_.Name)|$($_.AdapterRAM)\" }",
            ],
        )
        .unwrap_or_default(),
    )
}

#[cfg(target_os = "macos")]
fn platform_cards() -> Vec<Accelerator> {
    vec![Accelerator {
        family: Family::Metal,
        name: "Apple Metal".to_string(),
        memory_bytes: system_memory_bytes(),
        usable: true,
    }]
}

#[cfg(not(any(windows, target_os = "macos")))]
fn platform_cards() -> Vec<Accelerator> {
    parse_lspci(&run("lspci", &[]).unwrap_or_default())
}

fn vulkan_present() -> bool {
    #[cfg(windows)]
    {
        Path::new("C:/Windows/System32/vulkan-1.dll").is_file()
    }
    #[cfg(not(windows))]
    {
        Path::new("/usr/share/vulkan/icd.d").is_dir()
    }
}

fn system_memory_bytes() -> u64 {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        text.lines()
            .find_map(|line| {
                let value = line.strip_prefix("MemTotal:")?;
                let kilobytes: u64 = value.trim().split_whitespace().next()?.parse().ok()?;
                Some(kilobytes * 1024)
            })
            .unwrap_or(0)
    }
    #[cfg(target_os = "macos")]
    {
        run("sysctl", &["-n", "hw.memsize"])
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0)
    }
    #[cfg(windows)]
    {
        run(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
            ],
        )
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
    }
}

pub fn pick(
    engine: &SynthSpec,
    report: &Report,
    compute: &str,
    preference: Option<&str>,
) -> Device {
    let wanted: Vec<Family> = engine
        .devices
        .iter()
        .filter_map(|id| family_from_id(id))
        .filter(|family| *family != Family::Cpu)
        .collect();
    let chosen = preference
        .map(str::trim)
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("auto"))
        .and_then(family_from_id);
    if let Some(family) = chosen {
        if family == Family::Cpu {
            return Device {
                family,
                reason: format!("the setting for {} keeps it on the processor", engine.id),
            };
        }
        if !wanted.contains(&family) {
            return Device {
                family: Family::Cpu,
                reason: format!(
                    "the setting for {} asks for {}, which {} does not offer, so it stays on the processor",
                    engine.id,
                    family.id(),
                    engine.id
                ),
            };
        }
        if let Some(card) = usable(report, family) {
            return Device {
                family,
                reason: format!(
                    "{} uses {}, {} because its setting asks for {}",
                    engine.id,
                    card.name,
                    memory_label(card.memory_bytes),
                    family.id()
                ),
            };
        }
        return Device {
            family: Family::Cpu,
            reason: fallback(engine, &[family], report),
        };
    }
    if wanted.is_empty() {
        return Device {
            family: Family::Cpu,
            reason: format!("{} runs on the processor", engine.id),
        };
    }
    if compute.trim().eq_ignore_ascii_case("cpu") {
        return Device {
            family: Family::Cpu,
            reason: format!("the setting keeps {} on the processor", engine.id),
        };
    }
    for family in &wanted {
        if let Some(card) = usable(report, *family) {
            return Device {
                family: *family,
                reason: format!(
                    "{} uses {}, {}",
                    engine.id,
                    card.name,
                    memory_label(card.memory_bytes)
                ),
            };
        }
    }
    Device {
        family: Family::Cpu,
        reason: fallback(engine, &wanted, report),
    }
}

fn usable(report: &Report, family: Family) -> Option<&Accelerator> {
    report
        .accelerators
        .iter()
        .find(|card| card.usable && card.family == family)
}

fn fallback(engine: &SynthSpec, wanted: &[Family], report: &Report) -> String {
    match report
        .accelerators
        .iter()
        .find(|card| wanted.contains(&card.family))
    {
        Some(card) => format!(
            "{} is present but no installed runtime reports it, so {} stays on the processor",
            card.name, engine.id
        ),
        None => format!(
            "{} asks for {} and this machine has none, so it stays on the processor",
            engine.id,
            names(wanted)
        ),
    }
}

fn names(families: &[Family]) -> String {
    let ids: Vec<&str> = families.iter().map(|family| family.id()).collect();
    match ids.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            format!("{} or {last}", rest.join(", "))
        }
        _ => ids.join(""),
    }
}

#[cfg(test)]
pub(crate) fn parse_controllers_for_test(text: &str) -> Vec<Accelerator> {
    parse_controllers(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{RefWindow, SynthSpec};

    const PIPER: SynthSpec = SynthSpec {
        id: "piper",
        name: "Piper",
        licence: "GPL-3.0-or-later runtime, MIT voices",
        terms: "",
        commercial: true,
        devices: &["cpu"],
        sidecar: "engines/tts-piper",
        protocol: 1,
        voices: &["voice-pt"],
        window: RefWindow::Best,
        emotion: false,
        design: false,
        speed: crate::registry::Speed::Native,
        tune: None,
        default: true,
    };

    fn gpu_engine() -> SynthSpec {
        SynthSpec {
            id: "sherpa",
            name: "Sherpa",
            licence: "Apache-2.0",
            terms: "",
            commercial: true,
            devices: &["cuda", "cpu"],
            sidecar: "engines/tts-sherpa",
            protocol: 1,
            voices: &["voice-pt"],
            window: RefWindow::Best,
            emotion: false,
            design: false,
            speed: crate::registry::Speed::Native,
            tune: None,
            default: false,
        }
    }

    fn report(accelerators: Vec<Accelerator>) -> Report {
        Report {
            accelerators,
            cores: 12,
            memory_bytes: 16 * 1024 * 1024 * 1024,
        }
    }

    #[test]
    fn nvidia_smi_lines_become_usable_cards_with_real_memory() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n, 0\n");
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].family, Family::Cuda);
        assert_eq!(cards[0].name, "NVIDIA GeForce RTX 3060");
        assert_eq!(cards[0].memory_bytes, 12 * 1024 * 1024 * 1024);
        assert!(cards[0].usable);
        assert_eq!(memory_label(cards[0].memory_bytes), "12.0 GB");
    }

    #[test]
    fn a_driver_that_will_not_answer_contributes_no_card() {
        assert!(parse_nvidia("NVIDIA GeForce RTX 3060, [N/A]\n").is_empty());
        assert!(parse_nvidia("").is_empty());
    }

    #[test]
    fn the_operating_system_lists_a_card_no_runtime_reports() {
        let cards = parse_controllers("AMD Radeon RX 6600|0\nMicrosoft Basic Display Adapter|0\n");
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].family, Family::Rocm);
        assert!(!cards[0].usable);
        assert_eq!(memory_label(cards[0].memory_bytes), "memory not reported");
    }

    #[test]
    fn rocm_memory_lines_become_usable_cards() {
        let cards = parse_rocm("device,VRAM Total Memory (B)\ncard0,17163091968\n");
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].family, Family::Rocm);
        assert_eq!(cards[0].memory_bytes, 17_163_091_968);
        assert!(cards[0].usable);
    }

    #[test]
    fn the_same_card_is_not_listed_twice() {
        let mut cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        cards.extend(parse_controllers("NVIDIA GeForce RTX 3060|0\n"));
        deduplicate(&mut cards);
        assert_eq!(cards.len(), 1);
        assert!(cards[0].usable);
    }

    #[test]
    fn an_engine_that_only_names_the_processor_stays_there() {
        let device = pick(&PIPER, &report(Vec::new()), "auto", None);
        assert_eq!(device.family, Family::Cpu);
        assert_eq!(device.reason, "piper runs on the processor");
    }

    #[test]
    fn a_usable_card_is_chosen_over_the_processor() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let device = pick(&gpu_engine(), &report(cards), "auto", None);
        assert_eq!(device.family, Family::Cuda);
        assert!(
            device.reason.contains("NVIDIA GeForce RTX 3060"),
            "{}",
            device.reason
        );
        assert!(device.reason.contains("12.0 GB"), "{}", device.reason);
    }

    #[test]
    fn the_setting_keeps_an_engine_on_the_processor() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let device = pick(&gpu_engine(), &report(cards), "cpu", None);
        assert_eq!(device.family, Family::Cpu);
        assert!(device.reason.contains("the setting"), "{}", device.reason);
    }

    #[test]
    fn a_card_the_runtime_cannot_use_falls_back_with_the_reason() {
        let cards = parse_controllers("NVIDIA GeForce RTX 3060|0\n");
        let device = pick(&gpu_engine(), &report(cards), "auto", None);
        assert_eq!(device.family, Family::Cpu);
        assert!(
            device.reason.contains("NVIDIA GeForce RTX 3060"),
            "{}",
            device.reason
        );
        assert!(
            device.reason.contains("no installed runtime reports it"),
            "{}",
            device.reason
        );
    }

    #[test]
    fn a_card_of_another_family_does_not_stand_in_for_the_one_asked_for() {
        let cards = parse_controllers("AMD Radeon RX 6600|0\n");
        let device = pick(&gpu_engine(), &report(cards), "auto", None);
        assert_eq!(device.family, Family::Cpu);
        assert!(device.reason.contains("has none"), "{}", device.reason);
    }

    #[test]
    fn a_setting_for_one_engine_beats_the_setting_for_all() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let device = pick(&gpu_engine(), &report(cards), "cpu", Some("cuda"));
        assert_eq!(device.family, Family::Cuda);
        assert!(device.reason.contains("its setting"), "{}", device.reason);
    }

    #[test]
    fn a_setting_the_engine_does_not_offer_is_explained() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let device = pick(&PIPER, &report(cards), "auto", Some("cuda"));
        assert_eq!(device.family, Family::Cpu);
        assert!(
            device.reason.contains("does not offer"),
            "{}",
            device.reason
        );
        assert!(device.reason.contains("cuda"), "{}", device.reason);
    }

    #[test]
    fn a_setting_for_the_processor_keeps_the_engine_there() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let device = pick(&gpu_engine(), &report(cards), "auto", Some("cpu"));
        assert_eq!(device.family, Family::Cpu);
        assert!(
            device.reason.contains("the setting for sherpa"),
            "{}",
            device.reason
        );
        assert!(device.reason.contains("processor"), "{}", device.reason);
    }

    #[test]
    fn a_setting_that_is_auto_leaves_the_global_choice_alone() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let device = pick(&gpu_engine(), &report(cards), "auto", Some("auto"));
        assert_eq!(device.family, Family::Cuda);
    }

    #[test]
    fn a_setting_for_a_card_no_runtime_reports_falls_back() {
        let cards = parse_controllers("NVIDIA GeForce RTX 3060|0\n");
        let device = pick(&gpu_engine(), &report(cards), "auto", Some("cuda"));
        assert_eq!(device.family, Family::Cpu);
        assert!(
            device.reason.contains("no installed runtime reports it"),
            "{}",
            device.reason
        );
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn lspci_names_the_card_but_not_a_runtime() {
        let cards = parse_lspci("01:00.0 VGA compatible controller: Advanced Micro Devices, Inc. [AMD/ATI] Navi 23\n00:02.0 Display controller: Intel Corporation");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].family, Family::Rocm);
        assert!(!cards[0].usable);
    }

    #[test]
    fn a_machine_without_a_card_says_what_the_engine_asked_for() {
        let device = pick(&gpu_engine(), &report(Vec::new()), "auto", None);
        assert_eq!(device.family, Family::Cpu);
        assert!(device.reason.contains("cuda"), "{}", device.reason);
        assert!(device.reason.contains("has none"), "{}", device.reason);
    }

    #[test]
    fn the_detection_is_reused_inside_its_window_and_redone_after_it() {
        let at = Instant::now();
        assert!(within_window(at, at + Duration::from_secs(1)));
        assert!(!within_window(
            at,
            at + Duration::from_secs(CACHE_SECONDS + 1)
        ));
    }

    #[test]
    fn the_budget_is_the_memory_of_the_device_that_will_run_the_engine() {
        let cards = parse_nvidia("NVIDIA GeForce RTX 3060, 12288\n");
        let report = report(cards);
        assert_eq!(report.available(Family::Cuda), 12 * 1024 * 1024 * 1024);
        assert_eq!(report.available(Family::Cpu), 16 * 1024 * 1024 * 1024);
        assert_eq!(report.available(Family::Rocm), 0);
        assert_eq!(report.best_memory_mb(), Some(12 * 1024));
    }
}
