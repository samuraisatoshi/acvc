use std::fmt;

/// Every error carries a stable code, a hint and a retry flag.
/// Display output does not include them; agents read them as fields.
#[derive(Debug)]
pub struct Error {
    pub code: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
    pub message: String,
    pub context: Vec<(String, String)>,
}

/// Code used when a call site has not yet been classified.
pub const UNCLASSIFIED: &str = "unclassified";

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            code: UNCLASSIFIED,
            hint: "",
            retryable: false,
            message: message.into(),
            context: Vec::new(),
        }
    }

    pub fn coded(
        code: &'static str,
        hint: &'static str,
        retryable: bool,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            hint,
            retryable,
            message: message.into(),
            context: Vec::new(),
        }
    }

    pub fn ctx(mut self, key: impl Into<String>, value: impl fmt::Display) -> Self {
        self.context.push((key.into(), value.to_string()));
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)?;
        for (key, value) in &self.context {
            write!(f, " {key}={value}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_always_present_and_display_is_unchanged() {
        let plain = Error::new("boom").ctx("op", "x");
        assert_eq!(plain.code, UNCLASSIFIED);
        assert!(!plain.retryable);
        assert_eq!(plain.to_string(), "boom op=x");

        let coded = Error::coded("store_busy", "retry later", true, "busy");
        assert_eq!(coded.code, "store_busy");
        assert_eq!(coded.hint, "retry later");
        assert!(coded.retryable);
        assert_eq!(coded.to_string(), "busy");
    }
}
