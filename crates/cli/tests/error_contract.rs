// Every CLI failure prints one JSON body on stderr with a catalog code, its hint and retry flag.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn acvc(dir: &Path, args: &[&str]) -> (Option<i32>, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_acvc"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let body = serde_json::from_str(stderr.trim()).unwrap_or(Value::Null);
    (out.status.code(), body)
}

fn repo() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/acvc-tests/errors");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for args in [
        &["init", "--repo", "."][..],
        &["campaign", "create", "search", "--metric", "t:higher"],
    ] {
        assert_eq!(acvc(&dir, args).0, Some(0), "{args:?}");
    }
    dir
}

#[test]
fn failures_carry_the_code_that_names_their_cause() {
    let dir = repo();
    let zeros = "0".repeat(64);
    let missing = dir.join("missing").display().to_string();
    let cases: [(&[&str], &str); 7] = [
        (&["why", "--repo", ".", "zz"], "invalid_input"),
        (&["why", "--repo", ".", "00000000"], "variant_not_found"),
        (
            &["campaign", "create", "x", "--metric", "bad"],
            "invalid_input",
        ),
        (&["nosuch"], "invalid_usage"),
        (
            &["frontier", "--repo", ".", "--campaign", "nope"],
            "campaign_not_found",
        ),
        (
            &["frontier", "--repo", &missing, "--campaign", "search"],
            "repo_not_found",
        ),
        (
            &[
                "fetch",
                "--repo",
                ".",
                "--from",
                "127.0.0.1:1",
                "--variant",
                &zeros,
                "--campaign",
                "search",
            ],
            "network_failure",
        ),
    ];
    for (args, want) in cases {
        let (exit, body) = acvc(&dir, args);
        assert_eq!(exit, Some(1), "{args:?}");
        assert_eq!(body["code"], want, "{args:?}: {body}");
        let code = acvc_domain::lookup(want).unwrap();
        assert_eq!(body["hint"], code.hint(), "{args:?}");
        assert_eq!(body["retryable"], false, "{args:?}");
        assert!(
            body["error"].as_str().is_some_and(|m| !m.is_empty()),
            "{args:?}"
        );
    }
}
