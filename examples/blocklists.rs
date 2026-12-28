//! Writes src/blocklists.rs from the block lists of a copy of the specification:
//! cargo run --example blocklists -- <path to practical_ids>/blocklists

use std::{env, fs, path::Path};

fn main() {
    let folder = env::args()
        .nth(1)
        .expect("give the path of the blocklists folder of the specification");
    let mut files: Vec<_> = fs::read_dir(&folder)
        .expect("the folder can be read")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .collect();
    files.sort();
    let mut out = String::from(
        "// Made by `cargo run --example blocklists -- <path to practical_ids>/blocklists` from the block lists\n\
         // of the Practical IDs specification. The words come from the collections named in\n\
         // LICENSE-LDNOOBW and LICENSE-cuss beside this file.\n\n\
         pub(crate) const BLOCKLISTS: &[(&str, &[&str])] = &[\n",
    );
    for path in files {
        let language = path.file_stem().unwrap().to_str().unwrap();
        let words: Vec<String> = fs::read_to_string(&path)
            .unwrap()
            .lines()
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{w}\""))
            .collect();
        out += &format!("    (\"{language}\", &[{}]),\n", words.join(", "));
    }
    out += "];\n";
    fs::write(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/blocklists.rs"),
        out,
    )
    .unwrap();
}
