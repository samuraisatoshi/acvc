//! Published error codes. Each code has one hint and one retry flag.
//! Long rationale lives in obsidian-vault/12-Scope-Docs/CD-ACVC-09-erros-com-codigo.md.

use crate::error::Error;

/// One catalog entry. Constructed only through the constants below.
#[derive(Debug, PartialEq, Eq)]
pub struct Code {
    pub id: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

/// Error with no code yet. Seeing it in output means a path needs a code.
pub const UNCLASSIFIED: Code = Code {
    id: "unclassified",
    hint: "No code yet: report the message so the path gets one.",
    retryable: false,
};

pub const UNKNOWN_METHOD: Code = Code {
    id: "unknown_method",
    hint: "Use initialize, tools/list or tools/call.",
    retryable: false,
};

pub const UNKNOWN_TOOL: Code = Code {
    id: "unknown_tool",
    hint: "Call tools/list for the available tool names.",
    retryable: false,
};

pub const INVALID_ARGUMENTS: Code = Code {
    id: "invalid_arguments",
    hint: "Send arguments as a JSON object with the fields tools/list declares.",
    retryable: false,
};

/// Every code the program can return. Adding one means adding it here.
pub const CATALOG: &[&Code] = &[&UNCLASSIFIED, &UNKNOWN_METHOD, &UNKNOWN_TOOL, &INVALID_ARGUMENTS];

pub fn lookup(id: &str) -> Option<&'static Code> {
    CATALOG.iter().copied().find(|code| code.id == id)
}

/// Build an error that carries a catalog code.
pub fn coded(code: &'static Code, message: impl Into<String>) -> Error {
    Error::coded(code.id, code.hint, code.retryable, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_snake_case_and_hinted() {
        let mut seen = std::collections::BTreeSet::new();
        for code in CATALOG {
            assert!(seen.insert(code.id), "duplicate code {}", code.id);
            assert!(!code.hint.is_empty(), "{} has no hint", code.id);
            assert!(code.id.chars().all(|c| c.is_ascii_lowercase() || c == '_'));
        }
    }

    #[test]
    fn coded_error_carries_the_catalog_entry() {
        let err = coded(&UNKNOWN_TOOL, "unknown tool");
        assert_eq!(err.code, "unknown_tool");
        assert_eq!(err.hint, UNKNOWN_TOOL.hint);
        assert_eq!(lookup("unknown_tool"), Some(&UNKNOWN_TOOL));
        assert_eq!(lookup("nope"), None);
    }
}
