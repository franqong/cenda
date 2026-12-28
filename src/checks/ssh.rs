use std::fs;
use std::io;
use std::path::Path;

use crate::model::{Category, CheckResult, Status};

// Guarda los valores explícitos y las situaciones que impiden concluir el efecto.
#[derive(Default)]
struct SshConfig {
    permit_root_login: Vec<String>,
    password_authentication: Vec<String>,
    has_include: bool,
    has_match_block: bool,
}

// Lee el archivo principal y distingue entre archivo ausente y error de lectura.
pub fn audit_sshd_config(path: &Path) -> Vec<CheckResult> {
    match fs::read_to_string(path) {
        Ok(contents) => audit_sshd_content(&contents),
        Err(error) if error.kind() == io::ErrorKind::NotFound => vec![
            unknown_setting(
                "ssh_permit_root_login",
                "PermitRootLogin",
                "SSH configuration file was not found",
            ),
            unknown_setting(
                "ssh_password_authentication",
                "PasswordAuthentication",
                "SSH configuration file was not found",
            ),
        ],
        Err(error) => vec![
            CheckResult {
                id: String::from("ssh_permit_root_login"),
                category: Category::Ssh,
                status: Status::Error,
                message: format!("Could not read {}: {error}", path.display()),
                recommendation: None,
            },
            CheckResult {
                id: String::from("ssh_password_authentication"),
                category: Category::Ssh,
                status: Status::Error,
                message: format!("Could not read {}: {error}", path.display()),
                recommendation: None,
            },
        ],
    }
}

// Convierte cada directiva relevante en uno de los dos resultados de SSH.
fn audit_sshd_content(contents: &str) -> Vec<CheckResult> {
    let config = parse_sshd_config(contents);

    vec![
        evaluate_setting(
            "ssh_permit_root_login",
            "PermitRootLogin",
            &config.permit_root_login,
            &config,
        ),
        evaluate_setting(
            "ssh_password_authentication",
            "PasswordAuthentication",
            &config.password_authentication,
            &config,
        ),
    ]
}

// Lee directivas sin comentarios y conserva repeticiones para detectar ambigüedad.
fn parse_sshd_config(contents: &str) -> SshConfig {
    let mut config = SshConfig::default();

    for line in contents.lines() {
        let uncommented = line.split('#').next().unwrap_or_default();
        let mut parts = uncommented.split_whitespace();
        let Some(directive) = parts.next() else {
            continue;
        };

        if directive.eq_ignore_ascii_case("Include") {
            config.has_include = true;
            continue;
        }
        if directive.eq_ignore_ascii_case("Match") {
            config.has_match_block = true;
            continue;
        }

        let value = parts.next().unwrap_or_default().to_ascii_lowercase();
        if directive.eq_ignore_ascii_case("PermitRootLogin") {
            config.permit_root_login.push(value);
        } else if directive.eq_ignore_ascii_case("PasswordAuthentication") {
            config.password_authentication.push(value);
        }
    }

    config
}

// Solo evalúa un valor único cuando el archivo no tiene Include ni bloques Match.
fn evaluate_setting(
    id: &str,
    directive: &str,
    values: &[String],
    config: &SshConfig,
) -> CheckResult {
    if config.has_include || config.has_match_block || values.len() > 1 {
        let reason = if config.has_include {
            "configuration contains Include directives that are not resolved"
        } else if config.has_match_block {
            "configuration contains Match blocks whose effect is not evaluated"
        } else {
            "directive appears more than once"
        };
        return unknown_setting(id, directive, reason);
    }

    let Some(value) = values.first() else {
        return unknown_setting(id, directive, "no explicit value was found");
    };

    let (status, message, recommendation) = match directive {
        "PermitRootLogin" => match value.as_str() {
            "no" => (
                Status::Pass,
                "SSH root login is explicitly disabled",
                None,
            ),
            "yes" => (
                Status::Warn,
                "SSH root login is explicitly enabled",
                Some("Review whether remote root login is required"),
            ),
            "prohibit-password" | "without-password" => (
                Status::Info,
                "SSH root login permits non-password authentication",
                None,
            ),
            _ => (
                Status::Info,
                "Could not interpret the explicit PermitRootLogin value",
                None,
            ),
        },
        "PasswordAuthentication" => match value.as_str() {
            "no" => (
                Status::Pass,
                "SSH password authentication is explicitly disabled",
                None,
            ),
            "yes" => (
                Status::Warn,
                "SSH password authentication is explicitly enabled",
                Some("Review whether password authentication is required"),
            ),
            _ => (
                Status::Info,
                "Could not interpret the explicit PasswordAuthentication value",
                None,
            ),
        },
        _ => (
            Status::Info,
            "Could not interpret SSH configuration",
            None,
        ),
    };

    CheckResult {
        id: String::from(id),
        category: Category::Ssh,
        status,
        message: String::from(message),
        recommendation: recommendation.map(String::from),
    }
}

// Explica por qué no se pudo determinar un valor efectivo.
fn unknown_setting(id: &str, directive: &str, reason: &str) -> CheckResult {
    CheckResult {
        id: String::from(id),
        category: Category::Ssh,
        status: Status::Info,
        message: format!("Could not determine effective {directive}: {reason}"),
        recommendation: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{audit_sshd_config, audit_sshd_content};
    use crate::model::{CheckResult, Status};

    // Busca el estado de una directiva por el ID estable de su check.
    fn status_for<'a>(checks: &'a [CheckResult], id: &str) -> &'a Status {
        &checks
            .iter()
            .find(|check| check.id == id)
            .expect("requested SSH check should exist")
            .status
    }

    #[test]
    fn parses_values_with_spaces_tabs_and_comments() {
        let checks = audit_sshd_content(
            "# PermitRootLogin yes\n  permitrootlogin\tNO # inline comment\nPasswordAuthentication   yes\n",
        );

        assert!(matches!(
            status_for(&checks, "ssh_permit_root_login"),
            &Status::Pass
        ));
        assert!(matches!(
            status_for(&checks, "ssh_password_authentication"),
            &Status::Warn
        ));
    }

    #[test]
    fn absent_directives_are_informational() {
        let checks = audit_sshd_content("# no explicit settings\n");

        assert!(matches!(
            status_for(&checks, "ssh_permit_root_login"),
            &Status::Info
        ));
        assert!(matches!(
            status_for(&checks, "ssh_password_authentication"),
            &Status::Info
        ));
    }

    #[test]
    fn include_prevents_conclusive_results() {
        let checks = audit_sshd_content(
            "PermitRootLogin no\nInclude /etc/ssh/sshd_config.d/*.conf\n",
        );

        assert!(matches!(
            status_for(&checks, "ssh_permit_root_login"),
            &Status::Info
        ));
        assert!(matches!(
            status_for(&checks, "ssh_password_authentication"),
            &Status::Info
        ));
    }

    #[test]
    fn match_block_prevents_conclusive_results() {
        let checks = audit_sshd_content("PermitRootLogin no\nMatch User alice\n");

        assert!(matches!(
            status_for(&checks, "ssh_permit_root_login"),
            &Status::Info
        ));
    }

    #[test]
    fn repeated_directives_are_not_interpreted_as_effective() {
        let checks =
            audit_sshd_content("PasswordAuthentication no\nPasswordAuthentication yes\n");

        assert!(matches!(
            status_for(&checks, "ssh_password_authentication"),
            &Status::Info
        ));
    }

    #[test]
    fn warns_when_explicitly_enabled_settings_are_found() {
        let checks = audit_sshd_content("PermitRootLogin yes\nPasswordAuthentication no\n");

        assert!(matches!(
            status_for(&checks, "ssh_permit_root_login"),
            &Status::Warn
        ));
        assert!(matches!(
            status_for(&checks, "ssh_password_authentication"),
            &Status::Pass
        ));
    }

    #[test]
    fn unknown_values_are_informational() {
        let checks =
            audit_sshd_content("PermitRootLogin maybe\nPasswordAuthentication sometimes\n");

        assert!(matches!(
            status_for(&checks, "ssh_permit_root_login"),
            &Status::Info
        ));
        assert!(matches!(
            status_for(&checks, "ssh_password_authentication"),
            &Status::Info
        ));
    }

    #[test]
    fn missing_file_produces_informational_results() {
        let path = std::env::temp_dir().join(format!(
            "cenda-missing-sshd-config-{}",
            std::process::id()
        ));
        let checks = audit_sshd_config(&path);

        assert_eq!(checks.len(), 2);
        assert!(checks
            .iter()
            .all(|check| matches!(&check.status, &Status::Info)));
        assert!(checks
            .iter()
            .all(|check| check.message.contains("was not found")));
    }
}
