use std::fs;
use std::path::Path;

use crate::model::{ParseError, PasswdEntry};
use crate::model::{Category, CheckResult, Status};

pub fn parse_passwd_line(input: &str) -> Result<PasswdEntry, ParseError> {
    let fields: Vec<&str> = input.split(':').collect();

    if fields.len() != 7 {
        return Err(ParseError::InvalidFieldCount);
    }

    if fields[0].is_empty() {
        return Err(ParseError::EmptyUsername);
    }

    let uid = match fields[2].parse::<u32>() {
        Ok(value) => value,
        Err(_) => return Err(ParseError::InvalidUid),
    };

    let gid = match fields[3].parse::<u32>() {
        Ok(value) => value,
        Err(_) => return Err(ParseError::InvalidGid),
    };

    Ok(PasswdEntry {
        username: fields[0].to_string(),
        uid,
        gid,
        home: fields[5].to_string(),
        shell: fields[6].to_string(),
    })
}

// Lee el archivo y separa el error de IO del analisis del contenido
pub fn audit_passwd_file(path: &Path) -> Vec<CheckResult> {
    match fs::read_to_string(path) {
        Ok(contents) => audit_passwd_content(&contents),
        Err(error) => vec![CheckResult {
            id: String::from("passwd_read"),
            category: Category::Users,
            status: Status::Error,
            message: format!("Could not read {}: {error}", path.display()),
            recommendation: None,
        }],
    }
}

// Parser de cada linea. Genera resultados sin detenerse ante una entrada invalida
fn audit_passwd_content(contents: &str) -> Vec<CheckResult> {
    let mut entries = Vec::new();
    let mut malformed_lines = 0;

    for line in contents.lines() {
        // Las líneas en blanco separan registros; no son entradas de usuario.
        if line.trim().is_empty() {
            continue;
        }

        match parse_passwd_line(line) {
            Ok(entry) => entries.push(entry),
            Err(_) => malformed_lines += 1,
        }
    }

    let uid_zero_accounts = entries.iter().filter(|entry| entry.uid == 0).count();
    let additional_uid_zero_accounts = entries
        .iter()
        .filter(|entry| entry.uid == 0 && entry.username != "root")
        .count();
    let interactive_shell_accounts = entries
        .iter()
        .filter(|entry| is_potentially_interactive_shell(&entry.shell))
        .count();

    vec![
        CheckResult {
            id: String::from("passwd_entry_count"),
            category: Category::Users,
            status: Status::Info,
            message: format!("Users found: {}", entries.len()),
            recommendation: None,
        },
        CheckResult {
            id: String::from("passwd_interactive_shells"),
            category: Category::Users,
            status: Status::Info,
            message: format!("Interactive shell users: {interactive_shell_accounts}"),
            recommendation: None,
        },
        CheckResult {
            id: String::from("passwd_uid_zero_count"),
            category: Category::Users,
            status: Status::Info,
            message: format!("UID 0 accounts: {uid_zero_accounts}"),
            recommendation: None,
        },
        CheckResult {
            id: String::from("passwd_additional_uid_0"),
            category: Category::Users,
            status: if additional_uid_zero_accounts == 0 {
                Status::Pass
            } else {
                Status::Warn
            },
            message: if additional_uid_zero_accounts == 0 {
                String::from("No additional UID 0 accounts detected")
            } else {
                format!("Additional UID 0 accounts detected: {additional_uid_zero_accounts}")
            },
            recommendation: if additional_uid_zero_accounts == 0 {
                None
            } else {
                Some(String::from("Review whether these accounts are expected"))
            },
        },
        CheckResult {
            id: String::from("passwd_malformed_entries"),
            category: Category::Users,
            status: if malformed_lines == 0 {
                Status::Pass
            } else {
                Status::Warn
            },
            message: if malformed_lines == 0 {
                String::from("No malformed /etc/passwd entries detected")
            } else {
                format!("Malformed /etc/passwd entries: {malformed_lines}")
            },
            recommendation: None,
        },
    ]
}

// Reconoce una lista pequeña de shells interactivas. Es una heuristica
fn is_potentially_interactive_shell(shell: &str) -> bool {
    let shell_name = Path::new(shell)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");

    matches!(
        shell_name,
        "bash" | "sh" | "zsh" | "fish" | "ksh" | "csh" | "tcsh"
    )
}

#[cfg(test)]
mod tests {
    use super::parse_passwd_line;
    use super::{audit_passwd_content, is_potentially_interactive_shell};
    use crate::model::{ParseError, Status};

    #[test]
    fn parses_valid_passwd_line() {
        let input = "root:x:0:0:root:/root:/bin/bash";

        let entry = match parse_passwd_line(input) {
            Ok(entry) => entry,
            Err(_) => panic!("expected a valid passwd line"),
        };

        assert_eq!(entry.username, "root");
        assert_eq!(entry.uid, 0);
        assert_eq!(entry.gid, 0);
        assert_eq!(entry.home, "/root");
        assert_eq!(entry.shell, "/bin/bash")
    }

    #[test]
    fn rejects_line_with_wrong_field_count(){
        let result = parse_passwd_line("root:x:0");

        assert!(matches!(result, Err(ParseError::InvalidFieldCount)));
        assert!(matches!(
            parse_passwd_line(""),
            Err(ParseError::InvalidFieldCount)
        ));
    }

    #[test]
    fn rejects_empty_username() {
        let result = parse_passwd_line(":x:0:0:root:/root:/bin/bash");

        assert!(matches!(result, Err(ParseError::EmptyUsername)));
    }

    #[test]
    fn rejects_non_numeric_uid() {
        let result = parse_passwd_line("root:x:abc:0:root:/root:/bin/bash");

        assert!(matches!(result, Err(ParseError::InvalidUid)));
    }

    #[test]
    fn rejects_non_numeric_gid() {
        let result = parse_passwd_line("root:x:0:abc:root:/root:/bin/bash");

        assert!(matches!(result, Err(ParseError::InvalidGid)));
    }

    // Una linea invalida se cuenta, pero no descarta las entradas validas
    #[test]
    fn processes_valid_lines_and_counts_malformed_lines() {
        let checks = audit_passwd_content(
            "root:x:0:0:root:/root:/bin/bash\n\nbroken\nalice:x:1000:1000:Alice:/home/alice:/bin/sh\n",
        );

        assert!(checks.iter().any(|check| {
            check.id == "passwd_entry_count" && check.message == "Users found: 2"
        }));
        assert!(checks.iter().any(|check| {
            check.id == "passwd_malformed_entries"
                && matches!(&check.status, &Status::Warn)
                && check.message == "Malformed /etc/passwd entries: 1"
        }));
    }

    // Una cuenta distinta de root con UID 0 debe señalarse para revision
    #[test]
    fn detects_additional_uid_zero_accounts() {
        let checks = audit_passwd_content(
            "root:x:0:0:root:/root:/bin/bash\nbackup:x:0:0:Backup:/home/backup:/bin/bash\n",
        );

        assert!(checks.iter().any(|check| {
            check.id == "passwd_additional_uid_0"
                && matches!(&check.status, &Status::Warn)
                && check.message == "Additional UID 0 accounts detected: 1"
        }));
    }

    // La lista de shells es una heuristica y reconoce nombres (no universal)
    #[test]
    fn counts_interactive_shells_and_ignores_nologin() {
        let checks = audit_passwd_content(
            "alice:x:1000:1000:Alice:/home/alice:/bin/bash\nservice:x:100:100:Service:/srv/service:/usr/sbin/nologin\n",
        );

        assert!(checks.iter().any(|check| {
            check.id == "passwd_interactive_shells"
                && check.message == "Interactive shell users: 1"
        }));
        assert!(is_potentially_interactive_shell("/bin/zsh"));
        assert!(!is_potentially_interactive_shell("/usr/sbin/nologin"));
    }

    // Si root es la unica cuenta con UID 0, el check no debe generar warning
    #[test]
    fn passes_when_root_is_the_only_uid_zero_account() {
        let checks = audit_passwd_content("root:x:0:0:root:/root:/bin/bash\n");

        assert!(checks.iter().any(|check| {
            check.id == "passwd_uid_zero_count" && check.message == "UID 0 accounts: 1"
        }));
        assert!(checks.iter().any(|check| {
            check.id == "passwd_additional_uid_0"
                && matches!(&check.status, &Status::Pass)
                && check.message == "No additional UID 0 accounts detected"
        }));
    }
}