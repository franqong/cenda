use std::path::Path;

mod model;
mod checks;

fn main() {
    // La ruta se pasa al check
    let checks = checks::passwd::audit_passwd_file(Path::new("/etc/passwd"));

    println!("Linux Security Audit\n====================\n\n[USERS]");

    // La presentación usa los resultados; las reglas permanecen en passwd.rs
    for check in checks {
        let status = match check.status {
            model::Status::Pass => "PASS",
            model::Status::Warn => "WARN",
            model::Status::Info => "INFO",
            model::Status::Error => "ERROR",
        };

        println!("  {status:<5} {}", check.message);

        if let Some(recommendation) = check.recommendation {
            println!("      Recommendation: {recommendation}");
        }
    }
}
