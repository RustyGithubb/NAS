//! Forgejo (projets Git) : état du service, place prise et dernière sauvegarde. Installation et
//! script de sauvegarde : dépôt UnrealHub, `docs/installer-forgejo.md` et `docs/sauvegarder-forgejo.md`.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nas_proto::{Backup, BackupState, FORGEJO_UNIT, Forgejo, Service, ServiceState};
use serde::Deserialize;

const DATA: &str = "/var/lib/forgejo";
/// Résultat écrit par le script de sauvegarde.
const STATUS_FILE: &str = "/var/lib/forgejo-sauvegarde/etat.json";
const BACKUP_UNIT: &str = "forgejo-sauvegarde.service";
/// Mesure au plus une fois par heure : parcourir les projets fait travailler le disque.
const SIZE_PERIOD: Duration = Duration::from_secs(3600);

/// Contenu de `etat.json` (dates en secondes depuis 1970).
#[derive(Deserialize)]
struct Report {
    reussie: bool,
    #[serde(default)]
    message: String,
    derniere_reussie: Option<i64>,
}

#[derive(Default)]
struct Size {
    bytes: Option<u64>,
    measured: Option<Instant>,
    running: bool,
}

pub struct Monitor {
    simulated: bool,
    size: Arc<Mutex<Size>>,
}

impl Monitor {
    pub fn new(simulated: bool) -> Self {
        Monitor { simulated, size: Arc::default() }
    }

    pub fn get(&self, services: &[Service]) -> Forgejo {
        let now_s = crate::backend::now_ms() / 1000;
        if self.simulated {
            let report = format!(r#"{{"reussie": true, "message": "Sauvegarde faite.", "derniere_reussie": {}}}"#, now_s - 9 * 3600);
            return Forgejo { simulated: true, size: Some(38 << 30), ..read(services, Some(&report), now_s) };
        }
        // Fichier là mais illisible : à signaler, pas à confondre avec « jamais faite ».
        let report = match std::fs::read_to_string(STATUS_FILE) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            r => Some(r.unwrap_or_default()),
        };
        let mut f = read(services, report.as_deref(), now_s);
        if f.installed {
            f.size = self.size();
        }
        f
    }

    /// Dernière mesure connue ; en relance une, dans un fil à part, si elle est trop vieille.
    fn size(&self) -> Option<u64> {
        let mut s = self.size.lock().ok()?;
        if !s.running && s.measured.is_none_or(|t| t.elapsed() >= SIZE_PERIOD) {
            s.running = true;
            let size = self.size.clone();
            std::thread::spawn(move || {
                let bytes = dir_size(Path::new(DATA));
                if let Ok(mut s) = size.lock() {
                    *s = Size { bytes: Some(bytes), measured: Some(Instant::now()), running: false };
                }
            });
        }
        s.bytes
    }
}

/// `report` : contenu de `etat.json`, `None` s'il n'existe pas.
fn read(services: &[Service], report: Option<&str>, now_s: i64) -> Forgejo {
    // Relancé en boucle par systemd : il ne tient pas debout, c'est une panne.
    let state = |unit: &str| services.iter().find(|s| s.name == unit).map(|s| if s.sub == "auto-restart" { ServiceState::Failed } else { s.state });
    let Some(service) = state(FORGEJO_UNIT) else { return Forgejo::default() };
    let unit = state(BACKUP_UNIT);
    let parsed = report.map(serde_json::from_str::<Report>);
    let age_s = parsed.as_ref().and_then(|r| r.as_ref().ok()).and_then(|r| r.derniere_reussie).map(|t| (now_s - t).max(0) as u64);
    let (state, message) = match (unit, parsed) {
        (Some(ServiceState::Changing), _) => (BackupState::Running, String::new()),
        (_, Some(Ok(r))) if !r.reussie => (BackupState::Failed, r.message),
        (_, Some(Err(_))) => (BackupState::Failed, "Résultat de la sauvegarde illisible.".into()),
        // Tuée avant d'avoir pu l'écrire.
        (Some(ServiceState::Failed), _) => (BackupState::Failed, "Sauvegarde interrompue.".into()),
        (None, _) => (BackupState::NotInstalled, String::new()),
        (_, None) => (BackupState::Never, String::new()),
        (_, Some(Ok(_))) => (BackupState::Done, String::new()),
    };
    Forgejo { simulated: false, installed: true, service, size: None, backup: Backup { state, message, age_s } }
}

/// Taille d'un dossier, sans suivre les liens. Ce qui est illisible ou disparaît en route est ignoré.
fn dir_size(dir: &Path) -> u64 {
    let (mut total, mut todo) = (0, vec![dir.to_path_buf()]);
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            match entry.metadata() {
                Ok(m) if m.is_dir() => todo.push(entry.path()),
                Ok(m) => total += m.len(),
                Err(_) => {}
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn units(forgejo: Option<ServiceState>, backup: Option<ServiceState>) -> Vec<Service> {
        [(FORGEJO_UNIT, forgejo), (BACKUP_UNIT, backup)]
            .into_iter()
            .filter_map(|(name, state)| state.map(|state| Service { name: name.into(), description: String::new(), state, sub: String::new(), enabled: true }))
            .collect()
    }

    #[test]
    fn not_installed() {
        assert!(!read(&units(None, Some(ServiceState::Inactive)), None, NOW).installed);
    }

    #[test]
    fn crash_loop() {
        let mut list = units(Some(ServiceState::Changing), None);
        assert_eq!(read(&list, None, NOW).service, ServiceState::Changing);
        list[0].sub = "auto-restart".into();
        assert_eq!(read(&list, None, NOW).service, ServiceState::Failed);
    }

    #[test]
    fn backup_states() {
        use ServiceState::{Active, Changing, Failed, Inactive};
        let good = r#"{"reussie": true, "message": "Sauvegarde faite.", "date": 1799992790, "derniere_reussie": 1799992800, "pause_secondes": 2}"#;
        let bad = r#"{"reussie": false, "message": "Copie incomplète.", "date": 1799992790, "derniere_reussie": 1799900000, "pause_secondes": 0}"#;
        let first_bad = r#"{"reussie": false, "message": "Copie impossible.", "date": 1, "derniere_reussie": null, "pause_secondes": 0}"#;
        let cases = [
            (None, None, BackupState::NotInstalled, "", None),
            (Some(Inactive), None, BackupState::Never, "", None),
            (Some(Inactive), Some(good), BackupState::Done, "", Some(7200)),
            (Some(Failed), Some(bad), BackupState::Failed, "Copie incomplète.", Some(100_000)),
            (Some(Failed), Some(first_bad), BackupState::Failed, "Copie impossible.", None),
            // Échec effacé de systemd (`reset-failed`, redémarrage) : le fichier s'en souvient.
            (Some(Inactive), Some(bad), BackupState::Failed, "Copie incomplète.", Some(100_000)),
            (Some(Failed), Some(good), BackupState::Failed, "Sauvegarde interrompue.", Some(7200)),
            (Some(Failed), None, BackupState::Failed, "Sauvegarde interrompue.", None),
            (Some(Changing), Some(bad), BackupState::Running, "", Some(100_000)),
            (Some(Inactive), Some(""), BackupState::Failed, "Résultat de la sauvegarde illisible.", None),
            (Some(Inactive), Some("{}"), BackupState::Failed, "Résultat de la sauvegarde illisible.", None),
        ];
        for (unit, report, state, message, age_s) in cases {
            let f = read(&units(Some(Active), unit), report, NOW);
            assert_eq!((f.backup.state, f.backup.message.as_str(), f.backup.age_s), (state, message, age_s), "{unit:?} {report:?}");
        }
        // Horloge reculée : pas d'âge négatif.
        assert_eq!(read(&units(Some(Active), Some(Inactive)), Some(good), 0).backup.age_s, Some(0));
    }

    #[test]
    fn size() {
        let dir = std::env::temp_dir().join(format!("nas-forgejo-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("lfs/a")).unwrap();
        std::fs::write(dir.join("x"), [0; 10]).unwrap();
        std::fs::write(dir.join("lfs/a/y"), [0; 300]).unwrap();
        assert_eq!(dir_size(&dir), 310);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(dir_size(&dir), 0);
    }
}
