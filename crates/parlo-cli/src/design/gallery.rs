// SPDX-License-Identifier: AGPL-3.0-only

pub const GENDERS: &[&str] = &["male", "female"];
pub const AGES: &[&str] = &["child", "teenager", "young adult", "middle-aged", "elderly"];
pub const PITCHES: &[&str] = &[
    "very low pitch",
    "low pitch",
    "moderate pitch",
    "high pitch",
    "very high pitch",
];
pub const ACCENTS: &[&str] = &[
    "american accent",
    "australian accent",
    "british accent",
    "canadian accent",
    "chinese accent",
    "indian accent",
    "japanese accent",
    "korean accent",
    "portuguese accent",
    "russian accent",
];

pub const DIALECTS: &[(&str, &str)] = &[
    ("Henan", "河南话"),
    ("Shaanxi", "陕西话"),
    ("Sichuan", "四川话"),
    ("Guizhou", "贵州话"),
    ("Yunnan", "云南话"),
    ("Guilin", "桂林话"),
    ("Jinan", "济南话"),
    ("Shijiazhuang", "石家庄话"),
    ("Gansu", "甘肃话"),
    ("Ningxia", "宁夏话"),
    ("Qingdao", "青岛话"),
    ("Northeastern", "东北话"),
];

const IMPOSSIBLE: &[(&str, &[&str])] = &[
    ("child", &["very low pitch", "low pitch"]),
    ("teenager", &["very low pitch"]),
    ("elderly", &["very high pitch"]),
];

const WHISPER_AGES: &[&str] = &["young adult", "middle-aged", "elderly"];
const WHISPER_PITCHES: &[&str] = &["low pitch", "moderate pitch"];

fn plausible(age: &str, pitch: &str) -> bool {
    match IMPOSSIBLE.iter().find(|(name, _)| *name == age) {
        Some((_, pitches)) => !pitches.contains(&pitch),
        None => true,
    }
}

fn whispers(age: &str, pitch: &str) -> bool {
    WHISPER_AGES.contains(&age) && WHISPER_PITCHES.contains(&pitch)
}

fn slug(text: &str) -> String {
    text.chars()
        .map(|letter| if letter == ' ' { '-' } else { letter })
        .collect()
}

fn label(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
        None => String::new(),
    }
}

fn accent_name(accent: &str) -> &str {
    accent.strip_suffix(" accent").unwrap_or("")
}

fn pitch_name(pitch: &str) -> &str {
    pitch.strip_suffix(" pitch").unwrap_or(pitch)
}

const EN_MALE: &[&str] = &[
    "Aaron", "Adam", "Adrian", "Alex", "Andrew", "Anthony", "Ben", "Brian", "Caleb", "Charles",
    "Chris", "Daniel", "David", "Edward", "Eli", "Eric", "Ethan", "Felix", "Gabriel", "George",
    "Henry", "Isaac", "Jack", "Jacob", "James", "Jason", "Joseph", "Justin", "Kevin", "Leo",
    "Liam", "Lucas", "Marcus", "Mark", "Mason", "Michael", "Nathan", "Noah", "Oliver", "Owen",
    "Patrick", "Peter", "Robert", "Ryan", "Samuel", "Sean", "Steven", "Theo", "Thomas", "Timothy",
    "William",
];
const EN_FEMALE: &[&str] = &[
    "Abby", "Amelia", "Anna", "Aria", "Audrey", "Ava", "Bella", "Carol", "Chloe", "Clara", "Daisy",
    "Diana", "Elena", "Ella", "Emma", "Eva", "Fiona", "Gina", "Grace", "Hannah", "Helen", "Irene",
    "Isla", "Jade", "Julia", "Karen", "Laura", "Lauren", "Leah", "Lily", "Lucy", "Maria", "Maya",
    "Mia", "Nancy", "Nina", "Nora", "Olivia", "Paula", "Rachel", "Ruby", "Sandra", "Sarah",
    "Sophia", "Stella", "Teresa", "Victoria", "Violet", "Wendy", "Yvonne", "Zara", "Zoe",
];
const ZH_MALE: &[&str] = &[
    "Chen", "Feng", "Gang", "Hao", "Jian", "Jun", "Kai", "Lei", "Liang", "Long", "Ming", "Ning",
    "Peng", "Qiang", "Rui", "Shan", "Tao", "Wei", "Xiang", "Xin", "Yang", "Yi", "Yong", "Zhi",
    "Bo", "Chao", "Dong", "Fan", "Guo", "Han",
];
const ZH_FEMALE: &[&str] = &[
    "Fang", "Hua", "Jing", "Lan", "Li", "Lin", "Mei", "Na", "Qian", "Qing", "Rong", "Shu", "Ting",
    "Xia", "Yan", "Ying", "Yu", "Yue", "Zhen", "Ailing", "Bao", "Chun", "Dai", "Fen", "Hong",
    "Jiao", "Lian", "Man", "Ou", "Pei",
];
const HI_MALE: &[&str] = &[
    "Aarav",
    "Aditya",
    "Arjun",
    "Dev",
    "Dhruv",
    "Ishaan",
    "Kabir",
    "Karan",
    "Krishna",
    "Manav",
    "Mohit",
    "Nikhil",
    "Pranav",
    "Rahul",
    "Raj",
    "Rohan",
    "Sahil",
    "Siddharth",
    "Varun",
    "Vikram",
    "Yash",
    "Amit",
    "Ankit",
    "Gaurav",
    "Harsh",
    "Kunal",
    "Nitin",
    "Ravi",
    "Suresh",
];
const HI_FEMALE: &[&str] = &[
    "Aanya", "Aditi", "Ananya", "Divya", "Isha", "Kavya", "Meera", "Neha", "Nisha", "Pooja",
    "Priya", "Riya", "Saanvi", "Sakshi", "Shreya", "Simran", "Tanvi", "Trisha", "Zara", "Anika",
    "Deepa", "Kriti", "Lavanya", "Mansi", "Nikita", "Payal", "Rashmi", "Sneha", "Tanya",
];
const JA_MALE: &[&str] = &[
    "Haruto", "Yuto", "Sota", "Yuki", "Ren", "Kaito", "Hinata", "Haruki", "Yuma", "Koki", "Minato",
    "Sora", "Riku", "Kosei", "Asahi", "Takumi", "Shota", "Daiki", "Kazuki", "Ryota", "Naoki",
    "Sho", "Takeru", "Yusuke", "Hayato", "Kenta", "Ryo", "Tomoya", "Yudai",
];
const JA_FEMALE: &[&str] = &[
    "Yui", "Aoi", "Hana", "Sakura", "Mei", "Yuna", "Rin", "Mio", "Koharu", "Aya", "Miyu", "Sara",
    "Nanami", "Ichika", "Yuka", "Riko", "Miku", "Kokona", "Emi", "Nao", "Risa", "Mai", "Akari",
    "Honoka", "Kanon", "Rio", "Sayaka", "Tomoka", "Yumi", "Ren",
];
const KO_MALE: &[&str] = &[
    "Minjun", "Seojun", "Doyun", "Jiho", "Junseo", "Jisung", "Siwoo", "Taemin", "Woojin",
    "Hyunwoo", "Jihun", "Minjae", "Jaemin", "Gunwoo", "Seongmin", "Dohyun", "Youngho", "Joonho",
    "Kyungsoo", "Sangmin", "Jonghyun", "Chanwoo", "Taehyung", "Jungkook", "Namjoon", "Hoseok",
    "Jimin", "Seokjin", "Yoongi",
];
const KO_FEMALE: &[&str] = &[
    "Seoyeon",
    "Jiwoo",
    "Soyeon",
    "Yejin",
    "Chaeyoung",
    "Hayeon",
    "Jiwon",
    "Nari",
    "Somin",
    "Yuna",
    "Minji",
    "Sua",
    "Eunbi",
    "Jieun",
    "Sooyoung",
    "Yoojin",
    "Haeun",
    "Jiyoon",
    "Dahyun",
    "Nayeon",
    "Mina",
    "Tzuyu",
    "Jeongyeon",
    "Sana",
    "Jihyo",
    "Momo",
    "Eunji",
    "Yerin",
];
const PT_MALE: &[&str] = &[
    "Gabriel",
    "Lucas",
    "Pedro",
    "Matheus",
    "Rafael",
    "Felipe",
    "Bruno",
    "Gustavo",
    "Daniel",
    "Leonardo",
    "Tiago",
    "Eduardo",
    "Rodrigo",
    "Marcelo",
    "Andre",
    "Fernando",
    "Ricardo",
    "Alexandre",
    "Thiago",
    "Vinicius",
    "Caio",
    "Diego",
    "Henrique",
    "Igor",
    "Joao",
    "Leandro",
    "Marcos",
    "Paulo",
    "Renato",
];
const PT_FEMALE: &[&str] = &[
    "Ana", "Beatriz", "Camila", "Carolina", "Fernanda", "Gabriela", "Isabela", "Julia", "Larissa",
    "Letícia", "Mariana", "Natalia", "Patricia", "Rafaela", "Renata", "Sabrina", "Tatiana",
    "Vanessa", "Amanda", "Bianca", "Bruna", "Claudia", "Daniela", "Eduarda", "Flavia", "Helena",
    "Jessica", "Leticia", "Manuela", "Priscila",
];
const RU_MALE: &[&str] = &[
    "Ivan",
    "Dmitri",
    "Sergei",
    "Alexei",
    "Mikhail",
    "Andrei",
    "Nikolai",
    "Vladimir",
    "Pavel",
    "Yuri",
    "Roman",
    "Maxim",
    "Konstantin",
    "Oleg",
    "Viktor",
    "Boris",
    "Igor",
    "Anton",
    "Denis",
    "Evgeny",
    "Kirill",
    "Artem",
    "Nikita",
    "Timur",
    "Ruslan",
    "Stanislav",
    "Vadim",
    "Vasily",
    "Grigori",
    "Leonid",
];
const RU_FEMALE: &[&str] = &[
    "Anastasia",
    "Ekaterina",
    "Olga",
    "Natalia",
    "Svetlana",
    "Irina",
    "Elena",
    "Tatiana",
    "Yulia",
    "Maria",
    "Daria",
    "Anna",
    "Victoria",
    "Alina",
    "Polina",
    "Ksenia",
    "Valeria",
    "Sofia",
    "Margarita",
    "Ludmila",
    "Galina",
    "Nadezhda",
    "Lyudmila",
    "Veronika",
    "Kristina",
    "Marina",
    "Oksana",
    "Yana",
    "Zoya",
];
const EN_LAST: &[&str] = &[
    "Adams",
    "Allen",
    "Baker",
    "Brooks",
    "Brown",
    "Campbell",
    "Carter",
    "Clark",
    "Collins",
    "Cook",
    "Cooper",
    "Davis",
    "Diaz",
    "Edwards",
    "Evans",
    "Fisher",
    "Foster",
    "Garcia",
    "Gray",
    "Green",
    "Hall",
    "Harris",
    "Hill",
    "Hughes",
    "Jackson",
    "James",
    "Johnson",
    "Jones",
    "Kelly",
    "King",
    "Lee",
    "Lewis",
    "Lopez",
    "Martin",
    "Martinez",
    "Miller",
    "Mitchell",
    "Moore",
    "Morgan",
    "Morris",
    "Nelson",
    "Parker",
    "Perez",
    "Phillips",
    "Powell",
    "Price",
    "Reed",
    "Richardson",
    "Roberts",
    "Robinson",
    "Rogers",
    "Ross",
    "Russell",
    "Scott",
    "Smith",
    "Stewart",
    "Taylor",
    "Thomas",
    "Thompson",
    "Turner",
    "Walker",
    "Ward",
    "Watson",
    "White",
    "Williams",
    "Wilson",
    "Wood",
    "Young",
];
const ZH_LAST: &[&str] = &[
    "Wang", "Li", "Zhang", "Liu", "Chen", "Yang", "Huang", "Zhao", "Wu", "Zhou", "Xu", "Sun", "Ma",
    "Zhu", "Hu", "Guo", "He", "Gao", "Lin", "Luo", "Zheng", "Liang", "Xie", "Song", "Tang", "Han",
    "Feng", "Deng", "Cao", "Peng", "Xiao", "Tian", "Dong", "Pan", "Yuan", "Cai", "Jiang", "Yu",
    "Du", "Ye", "Cheng", "Wei", "Su", "Lu", "Ding", "Ren", "Shen", "Yao", "Qiu", "Zou",
];
const HI_LAST: &[&str] = &[
    "Sharma",
    "Verma",
    "Singh",
    "Gupta",
    "Patel",
    "Kumar",
    "Jain",
    "Mehta",
    "Shah",
    "Agarwal",
    "Bansal",
    "Chopra",
    "Malhotra",
    "Kapoor",
    "Khanna",
    "Bhatia",
    "Saxena",
    "Mishra",
    "Pandey",
    "Tiwari",
    "Dubey",
    "Yadav",
    "Chauhan",
    "Rajput",
    "Thakur",
    "Joshi",
    "Trivedi",
    "Pathak",
    "Shukla",
    "Srivastava",
    "Rastogi",
    "Goel",
    "Arora",
    "Sethi",
    "Anand",
    "Bajaj",
    "Bakshi",
];
const JA_LAST: &[&str] = &[
    "Sato",
    "Suzuki",
    "Takahashi",
    "Tanaka",
    "Watanabe",
    "Ito",
    "Yamamoto",
    "Nakamura",
    "Kobayashi",
    "Kato",
    "Yoshida",
    "Yamada",
    "Sasaki",
    "Yamaguchi",
    "Saito",
    "Matsumoto",
    "Inoue",
    "Kimura",
    "Hayashi",
    "Shimizu",
    "Yamazaki",
    "Mori",
    "Abe",
    "Ikeda",
    "Hashimoto",
    "Yamashita",
    "Ishikawa",
    "Nakajima",
    "Maeda",
    "Fujita",
    "Ogawa",
    "Goto",
    "Okada",
    "Hasegawa",
    "Murakami",
    "Kondo",
];
const KO_LAST: &[&str] = &[
    "Kim", "Lee", "Park", "Choi", "Jung", "Kang", "Cho", "Yoon", "Jang", "Lim", "Han", "Oh", "Seo",
    "Shin", "Kwon", "Hwang", "Ahn", "Song", "Yoo", "Hong", "Moon", "Yang", "Bae", "Baek", "Na",
    "Nam", "Ryu", "Moon", "Ko", "Gwak", "Son", "Jin", "Im", "Ha", "Jeon", "Noh", "Min",
];
const PT_LAST: &[&str] = &[
    "Silva",
    "Santos",
    "Oliveira",
    "Souza",
    "Rodrigues",
    "Ferreira",
    "Alves",
    "Pereira",
    "Lima",
    "Gomes",
    "Costa",
    "Ribeiro",
    "Martins",
    "Carvalho",
    "Almeida",
    "Lopes",
    "Soares",
    "Fernandes",
    "Vieira",
    "Barbosa",
    "Rocha",
    "Dias",
    "Nascimento",
    "Andrade",
    "Moreira",
    "Nunes",
    "Marques",
    "Machado",
    "Mendes",
    "Freitas",
    "Cardoso",
    "Ramos",
    "Gonçalves",
    "Santana",
    "Teixeira",
];
const RU_LAST: &[&str] = &[
    "Ivanov",
    "Smirnov",
    "Kuznetsov",
    "Popov",
    "Sokolov",
    "Lebedev",
    "Kozlov",
    "Novikov",
    "Morozov",
    "Petrov",
    "Volkov",
    "Solovyov",
    "Vasilyev",
    "Zaytsev",
    "Pavlov",
    "Semenov",
    "Golubev",
    "Vinogradov",
    "Bogdanov",
    "Vorobyov",
    "Fyodorov",
    "Mikhailov",
    "Belyaev",
    "Tarasov",
    "Belov",
    "Komarov",
    "Orlov",
    "Kiselev",
    "Makarov",
    "Andreev",
    "Kovalev",
    "Ilyin",
    "Gusev",
    "Titov",
    "Kuzmin",
];

fn unique_name(gender: &str, group: &str, name_index: usize) -> String {
    let (firsts, lasts) = match (group, gender) {
        ("zh", "female") => (ZH_FEMALE, ZH_LAST),
        ("zh", _) => (ZH_MALE, ZH_LAST),
        ("hi", "female") => (HI_FEMALE, HI_LAST),
        ("hi", _) => (HI_MALE, HI_LAST),
        ("ja", "female") => (JA_FEMALE, JA_LAST),
        ("ja", _) => (JA_MALE, JA_LAST),
        ("ko", "female") => (KO_FEMALE, KO_LAST),
        ("ko", _) => (KO_MALE, KO_LAST),
        ("pt", "female") => (PT_FEMALE, PT_LAST),
        ("pt", _) => (PT_MALE, PT_LAST),
        ("ru", "female") => (RU_FEMALE, RU_LAST),
        ("ru", _) => (RU_MALE, RU_LAST),
        (_, "female") => (EN_FEMALE, EN_LAST),
        _ => (EN_MALE, EN_LAST),
    };
    let first = firsts[name_index % firsts.len()];
    let last = lasts[(name_index / firsts.len()) % lasts.len()];
    format!("{first} {last}")
}

fn character_phrase(age: &str, pitch: &str, whisper: bool) -> String {
    let tone = match age {
        "child" => "Youthful",
        "teenager" => "Fresh",
        "young adult" => "Bright",
        "middle-aged" => "Steady",
        "elderly" => "Warm",
        _ => "Calm",
    };
    let pitch_word = match pitch {
        "very low pitch" => "deep",
        "low pitch" => "low",
        "moderate pitch" => "balanced",
        "high pitch" => "bright",
        "very high pitch" => "airy",
        _ => "natural",
    };
    if whisper {
        format!("{tone}, soft-spoken")
    } else {
        format!("{tone} and {pitch_word}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Designed {
    pub id: String,
    pub name: String,
    pub character: String,
    pub tags: String,
    pub language: &'static str,
    pub gender: String,
    pub age: String,
    pub pitch: String,
    pub accent: String,
    pub dialect: String,
    pub whisper: bool,
}

struct Parts<'a> {
    gender: &'a str,
    age: &'a str,
    pitch: &'a str,
    accent: Option<&'a str>,
    dialect: Option<(&'a str, &'a str)>,
    whisper: bool,
    group: &'static str,
    name_index: usize,
}

fn build(parts: Parts<'_>) -> Designed {
    let Parts {
        gender,
        age,
        pitch,
        accent,
        dialect,
        whisper,
        group,
        name_index,
    } = parts;
    let mut tags = vec![gender.to_string(), age.to_string(), pitch.to_string()];
    if whisper {
        tags.push("whisper".to_string());
    }
    let mut id = format!(
        "design-{}-{}-{}",
        gender,
        slug(age),
        slug(pitch_name(pitch))
    );
    if whisper {
        id.push_str("-whisper");
    }
    match dialect {
        Some((name, tag)) => {
            tags.push(tag.to_string());
            id.push('-');
            id.push_str(&name.to_lowercase());
            name.to_string()
        }
        None => {
            if let Some(accent) = accent {
                tags.push(accent.to_string());
            }
            let name = accent_name(accent.unwrap_or(""));
            if !name.is_empty() {
                id.push('-');
                id.push_str(&name.to_lowercase());
            }
            name.to_string()
        }
    };
    let character = character_phrase(age, pitch, whisper);
    let name = unique_name(gender, group, name_index);
    Designed {
        id: id.to_lowercase(),
        name,
        character,
        tags: tags.join(", "),
        language: if dialect.is_some() { "zh" } else { "en" },
        gender: gender.to_string(),
        age: age.to_string(),
        pitch: pitch.to_string(),
        accent: accent.map(label).unwrap_or_default(),
        dialect: dialect
            .map(|(name, _)| name.to_string())
            .unwrap_or_default(),
        whisper,
    }
}

/// What reading a voice id means: words the engine builds a voice from, a voice
/// from the catalogue that is no longer offered, or a voice offered today.
pub enum Spoken {
    Designed(String),
    Retired,
    Voice,
}

/// A listed voice is designed when the engine can build it. A designed voice
/// with no engine behind it is retired, and the caller reads with a fallback.
pub fn spoken(voice: &str, engine_ready: bool) -> Spoken {
    match (by_id(voice), engine_ready) {
        (Some(listed), true) => Spoken::Designed(listed.tags.clone()),
        (Some(_), false) => Spoken::Retired,
        (None, _) => Spoken::Voice,
    }
}

/// Every voice the design engine can build: the English accents and the Chinese
/// dialects, less the pairs no person has.
pub fn all() -> &'static [Designed] {
    static LISTED: std::sync::OnceLock<Vec<Designed>> = std::sync::OnceLock::new();
    LISTED.get_or_init(gallery)
}

pub fn by_id(voice: &str) -> Option<&'static Designed> {
    all().iter().find(|listed| listed.id == voice)
}

fn language_group(accent: Option<&str>, dialect: Option<(&str, &str)>) -> &'static str {
    if dialect.is_some() {
        return "zh";
    }
    match accent.unwrap_or("") {
        "chinese accent" => "zh",
        "indian accent" => "hi",
        "japanese accent" => "ja",
        "korean accent" => "ko",
        "portuguese accent" => "pt",
        "russian accent" => "ru",
        _ => "en",
    }
}

pub fn gallery() -> Vec<Designed> {
    let accents: Vec<Option<&str>> = std::iter::once(None)
        .chain(ACCENTS.iter().copied().map(Some))
        .collect();
    let mut out = Vec::new();
    for gender in GENDERS {
        let mut counters: std::collections::BTreeMap<&'static str, usize> =
            std::collections::BTreeMap::new();
        for age in AGES {
            for pitch in PITCHES {
                if !plausible(age, pitch) {
                    continue;
                }
                for accent in &accents {
                    let group = language_group(*accent, None);
                    let name_index = *counters.get(group).unwrap_or(&0);
                    *counters.entry(group).or_insert(0) += 1;
                    out.push(build(Parts {
                        gender,
                        age,
                        pitch,
                        accent: *accent,
                        dialect: None,
                        whisper: false,
                        group,
                        name_index,
                    }));
                    if whispers(age, pitch) {
                        let name_index = *counters.get(group).unwrap_or(&0);
                        *counters.entry(group).or_insert(0) += 1;
                        out.push(build(Parts {
                            gender,
                            age,
                            pitch,
                            accent: *accent,
                            dialect: None,
                            whisper: true,
                            group,
                            name_index,
                        }));
                    }
                }
                for dialect in DIALECTS {
                    let group = "zh";
                    let name_index = *counters.get(group).unwrap_or(&0);
                    *counters.entry(group).or_insert(0) += 1;
                    out.push(build(Parts {
                        gender,
                        age,
                        pitch,
                        accent: None,
                        dialect: Some(*dialect),
                        whisper: false,
                        group,
                        name_index,
                    }));
                }
            }
        }
    }
    out
}
