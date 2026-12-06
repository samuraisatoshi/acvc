//! Guard: store and app production code never builds an unclassified error.
//! Rationale: obsidian-vault/12-Scope-Docs/CD-ACVC-09-erros-com-codigo.md.

use std::fs;
use std::path::Path;

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).expect("read src dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn store_and_app_never_build_unclassified_errors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&root.join("store/src"), &mut files);
    rust_files(&root.join("app/src"), &mut files);
    assert!(!files.is_empty(), "no source files found");

    let mut offenders = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("read source");
        for (number, line) in text.lines().enumerate() {
            if line.contains("Error::new(") {
                offenders.push(format!("{}:{}", file.display(), number + 1));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "unclassified errors, use acvc_domain::coded with a catalog code:\n{}",
        offenders.join("\n")
    );
}
