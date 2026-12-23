#![forbid(unsafe_code)]

fn main() {
    if let Err(err) = acvc_cli::run() {
        eprintln!("{}", acvc_cli::error_body(&err));
        std::process::exit(1);
    }
}
