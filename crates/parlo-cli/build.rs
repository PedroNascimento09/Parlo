use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("the manifest folder");
    let folder = Path::new(&manifest).join("src/registry/synthesis");
    let mut table = String::from("pub const SYNTHESIS: &[SynthSpec] = &[\n");
    for name in ["neural.rs", "classic.rs", "extra.rs"] {
        let path = folder.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        table.push_str(&fs::read_to_string(&path).expect("a synthesis part"));
        table.push('\n');
    }
    table.push_str("];\n");
    let out =
        Path::new(&env::var("OUT_DIR").expect("the output folder")).join("synthesis_table.rs");
    fs::write(out, table).expect("the generated synthesis table");
}
