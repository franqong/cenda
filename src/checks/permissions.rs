use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::model::{Category, CheckResult, Status};

// Indica cuál regla de permisos se debe aplicar.
#[derive(Clone, Copy)]
enum CriticalFile {
    Passwd,
    Group,
    Shadow,
}

// Devuelve un identificador estable para cada check de permisos.
impl CriticalFile {
    fn id(self) -> &'static str {
        match self {
            CriticalFile::Passwd => "permissions_passwd",
            CriticalFile::Group => "permissions_group",
            CriticalFile::Shadow => "permissions_shadow",
        }
    }
}

// Inspecciona los tres archivos y devuelve un resultado por cada uno.
pub fn audit_critical_files(passwd: &Path, group: &Path, shadow: &Path) -> Vec<CheckResult> {
    vec![
        audit_file(passwd, CriticalFile::Passwd),
        audit_file(group, CriticalFile::Group),
        audit_file(shadow, CriticalFile::Shadow),
    ]
}

// Lee metadata del archivo y delega la decisión a la regla pura.
fn audit_file(path: &Path, file: CriticalFile) -> CheckResult {
    match fs::metadata(path) {
        Ok(metadata) => evaluate_mode(file, metadata.permissions().mode()),
        Err(error) => CheckResult {
            id: String::from(file.id()),
            category: Category::Permissions,
            status: Status::Error,
            message: format!("Could not inspect {}: {error}", path.display()),
            recommendation: None,
        },
    }
}

// Evalúa los bits de modo sin depender del filesystem.
fn evaluate_mode(file: CriticalFile, mode: u32) -> CheckResult {
    // 0o004 es lectura para others; 0o022 es escritura para group u others.
    let (has_problem, pass_message, warning_message) = match file {
        CriticalFile::Shadow => (
            mode & 0o004 != 0,
            "/etc/shadow is not world-readable",
            "/etc/shadow is world-readable",
        ),
        CriticalFile::Passwd => (
            mode & 0o022 != 0,
            "/etc/passwd is not writable by group or other users",
            "/etc/passwd is writable by group or other users",
        ),
        CriticalFile::Group => (
            mode & 0o022 != 0,
            "/etc/group is not writable by group or other users",
            "/etc/group is writable by group or other users",
        ),
    };

    // Una regla incumplida genera Warn; si se cumple, genera Pass.
    let (status, message, recommendation) = if has_problem {
        (
            Status::Warn,
            warning_message,
            Some(String::from("Review the file permissions")),
        )
    } else {
        (Status::Pass, pass_message, None)
    };

    CheckResult {
        id: String::from(file.id()),
        category: Category::Permissions,
        status,
        message: String::from(message),
        recommendation,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{CriticalFile, audit_file, evaluate_mode};
    use crate::model::Status;

    // Shadow no debe ser legible por others.
    #[test]
    fn warns_when_shadow_is_readable_by_others() {
        let check = evaluate_mode(CriticalFile::Shadow, 0o644);
        assert!(matches!(check.status, Status::Warn));
    }

    // La lectura por group sola se permite para contemplar distintas distribuciones.
    #[test]
    fn passes_when_shadow_is_readable_by_group_only() {
        let check = evaluate_mode(CriticalFile::Shadow, 0o640);
        assert!(matches!(check.status, Status::Pass));
    }

    // Passwd puede ser legible por todos si group y others no pueden escribir.
    #[test]
    fn passes_when_passwd_is_world_readable_but_not_writable() {
        let check = evaluate_mode(CriticalFile::Passwd, 0o644);
        assert!(matches!(check.status, Status::Pass));
    }

    // La escritura por group debe producir un warning para passwd.
    #[test]
    fn warns_when_passwd_is_writable_by_group() {
        let check = evaluate_mode(CriticalFile::Passwd, 0o664);
        assert!(matches!(check.status, Status::Warn));
    }

    // La escritura por others debe producir un warning para group.
    #[test]
    fn warns_when_group_is_writable_by_others() {
        let check = evaluate_mode(CriticalFile::Group, 0o646);
        assert!(matches!(check.status, Status::Warn));
    }

    // Un path ausente produce Error en ese check; no provoca un panic.
    #[test]
    fn reports_error_when_file_metadata_cannot_be_read() {
        let missing_path = PathBuf::from(format!(
            "{}/cenda-missing-permissions-test-{}",
            std::env::temp_dir().display(),
            std::process::id()
        ));
        let check = audit_file(&missing_path, CriticalFile::Passwd);

        assert!(matches!(check.status, Status::Error));
        assert!(check.message.contains("Could not inspect"));
    }
}
