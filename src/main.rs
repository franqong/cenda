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

    // Los checks de permisos inspeccionan metadata y no leen el contenido
    let permission_checks = checks::permissions::audit_critical_files(
        Path::new("/etc/passwd"),
        Path::new("/etc/group"),
        Path::new("/etc/shadow"),
    );

    println!("\n[PERMISSIONS]");

    // Se muestran los hallazgos de permisos usando el mismo modelo de estado
    for check in permission_checks {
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

    // El check SSH solo afirma lo que puede determinar del archivo principal.
    let ssh_checks =
        checks::ssh::audit_sshd_config(Path::new("/etc/ssh/sshd_config"));

    println!("\n[SSH]");

    // Se muestran los hallazgos de SSH con el mismo formato de estado.
    for check in ssh_checks {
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
