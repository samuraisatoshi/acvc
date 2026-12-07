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

pub const NOT_FOUND: Code = Code {
    id: "not_found",
    hint: "Check the id, name or path; the list command shows what exists.",
    retryable: false,
};

pub const ALREADY_EXISTS: Code = Code {
    id: "already_exists",
    hint: "Use the existing item, or choose a new name.",
    retryable: false,
};

pub const INVALID_INPUT: Code = Code {
    id: "invalid_input",
    hint: "Fix the argument named in the context and send it again.",
    retryable: false,
};

pub const CONFLICT: Code = Code {
    id: "conflict",
    hint: "The stored state does not allow this request; change the request, not the store.",
    retryable: false,
};

pub const INTEGRITY_FAILURE: Code = Code {
    id: "integrity_failure",
    hint: "Stored data does not match its hash or format. Do not retry; run the integrity check.",
    retryable: false,
};

pub const IO_FAILURE: Code = Code {
    id: "io_failure",
    hint: "A file operation failed; check the path and its permissions.",
    retryable: false,
};

pub const STORE_SQL: Code = Code {
    id: "store_sql",
    hint: "The database returned an error; run the command again, and report it if it repeats.",
    retryable: false,
};

pub const STORE_BUSY: Code = Code {
    id: "store_busy",
    hint: "Another writer holds the store. Wait, then send the same command again.",
    retryable: true,
};

pub const GIT_FAILURE: Code = Code {
    id: "git_failure",
    hint: "A git command failed; check the repository with git status, then retry.",
    retryable: false,
};

pub const INTERNAL: Code = Code {
    id: "internal",
    hint: "An internal state was lost. Run the command in a new process; report it if it repeats.",
    retryable: false,
};

/// Every code the program can return. Adding one means adding it here.
pub const CATALOG: &[&Code] = &[
    &UNCLASSIFIED,
    &UNKNOWN_METHOD,
    &UNKNOWN_TOOL,
    &INVALID_ARGUMENTS,
    &NOT_FOUND,
    &ALREADY_EXISTS,
    &INVALID_INPUT,
    &CONFLICT,
    &INTEGRITY_FAILURE,
    &IO_FAILURE,
    &STORE_SQL,
    &STORE_BUSY,
    &GIT_FAILURE,
    &INTERNAL,
];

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
