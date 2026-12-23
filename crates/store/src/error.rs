use std::io;
use std::path::Path;

use acvc_domain::Error;
use rusqlite::ErrorCode;

pub(crate) fn io_err(err: io::Error, op: &str, path: &Path) -> Error {
    acvc_domain::coded(&acvc_domain::IO_FAILURE, err.to_string())
        .ctx("op", op)
        .ctx("path", path.display().to_string())
}

pub(crate) fn sql_err(err: rusqlite::Error, op: &str) -> Error {
    let code = match err.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => &acvc_domain::STORE_BUSY,
        Some(ErrorCode::ConstraintViolation) => &acvc_domain::CONFLICT,
        _ => &acvc_domain::STORE_SQL,
    };
    acvc_domain::coded(code, err.to_string()).ctx("op", op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn a_write_against_a_held_lock_is_store_busy_and_retryable() {
        let dir = std::env::temp_dir().join(format!("acvc-busy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("graph.sqlite");
        let holder = Connection::open(&path).unwrap();
        holder
            .execute_batch("CREATE TABLE t(x); BEGIN EXCLUSIVE; INSERT INTO t VALUES (1);")
            .unwrap();
        let writer = Connection::open(&path).unwrap();
        let err = writer.execute("INSERT INTO t VALUES (2)", []).unwrap_err();
        let err = sql_err(err, "insert");
        assert_eq!(err.code(), acvc_domain::STORE_BUSY);
        assert!(err.retryable());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn other_sql_errors_are_not_retryable() {
        let conn = Connection::open_in_memory().unwrap();
        let err = sql_err(
            conn.execute("SELECT * FROM missing", []).unwrap_err(),
            "select",
        );
        assert_eq!(err.code(), acvc_domain::STORE_SQL);
        assert!(!err.retryable());
    }
}
