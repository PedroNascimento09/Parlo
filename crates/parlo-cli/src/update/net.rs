// SPDX-License-Identifier: AGPL-3.0-only

pub(crate) fn fetch(url: &str) -> Result<String, String> {
    let output = if cfg!(target_os = "windows") {
        crate::quiet::command("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; (Invoke-WebRequest -UseBasicParsing -Uri $env:PARLO_RELEASE_URL).Content",
            ])
            .env("PARLO_RELEASE_URL", url)
            .output()
    } else {
        crate::quiet::command("curl").args(["-fsSL", url]).output()
    }
    .map_err(|error| format!("cannot reach the release feed: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cannot read the release feed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
pub(crate) fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let output = crate::quiet::command(program)
        .args(args)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
