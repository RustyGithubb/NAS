//! Panneau Forgejo du Tableau de bord (projets Git) : état, place prise, dernière sauvegarde, et
//! redémarrage après confirmation.

use eframe::egui::{self, RichText, Sense, vec2};
use nas_proto::{Action, BackupState, FORGEJO_UNIT, Forgejo, ServiceState};

use super::dashboard::{PANE_PAD, ROW_H, TITLE_H, bytes, elapsed};
use crate::server::Server;
use crate::{theme, widgets};

/// Sauvegarde plus vieille que ça : une nuit a été manquée.
const LATE_S: u64 = 36 * 3600;
/// Raison d'un échec, sur deux lignes au plus.
const REASON_H: f32 = 40.0;
/// Résultat d'un redémarrage.
const RESULT_H: f32 = 28.0;

/// Arrêté par la sauvegarde, qui le relance : rien d'anormal.
fn paused(f: &Forgejo) -> bool {
    f.backup.state == BackupState::Running && f.service != ServiceState::Active
}

fn stopped(f: &Forgejo) -> bool {
    matches!(f.service, ServiceState::Inactive | ServiceState::Failed) && !paused(f)
}

fn late(f: &Forgejo) -> bool {
    f.backup.age_s.is_some_and(|s| s > LATE_S)
}

/// Ce qui mérite d'être dit en haut du Tableau de bord.
pub fn alerts(f: &Forgejo) -> Vec<&'static str> {
    let mut out = Vec::new();
    if stopped(f) {
        out.push(t!("Forgejo arrêté", "Forgejo stopped"));
    }
    match f.backup.state {
        BackupState::Failed => out.push(t!("Sauvegarde ratée", "Backup failed")),
        BackupState::NotInstalled | BackupState::Never => out.push(t!("Projets pas sauvegardés", "Projects not backed up")),
        BackupState::Done | BackupState::Running if late(f) => out.push(t!("Sauvegarde en retard", "Backup overdue")),
        BackupState::Done | BackupState::Running => {}
    }
    out
}

/// Hauteur du panneau : il ne prend que la place de ses lignes.
pub fn height(f: &Forgejo, result: bool) -> f32 {
    let reason = if f.backup.message.is_empty() { 0.0 } else { REASON_H };
    2.0 * PANE_PAD + TITLE_H + 3.0 * ROW_H + reason + if result { RESULT_H } else { 0.0 }
}

pub fn show(ui: &mut egui::Ui, server: &Server, addr: &str, f: &Forgejo, busy: bool, result: Option<&nas_proto::ActionResult>) {
    // Liée au serveur : en changer ne laisse pas la question ouverte pour un autre.
    let asked = egui::Id::unique(("forgejo_restart", addr));
    let backing_up = f.backup.state == BackupState::Running;
    // Une sauvegarde commence pendant la question : elle est retirée.
    let asking = ui.data(|d| d.get_temp::<bool>(asked)).unwrap_or(false) && !backing_up && !busy;
    widgets::pane_title(ui, "Forgejo", |ui| {
        if busy {
            ui.spinner();
        } else if !asking {
            let why = t!("Attends la fin de la sauvegarde", "Wait for the backup to finish");
            let button = ui.add_enabled(!backing_up, egui::Button::new(t!("Redémarrer", "Restart"))).on_disabled_hover_text(why);
            if button.clicked() {
                ui.data_mut(|d| d.insert_temp(asked, true));
            }
        }
        if f.simulated {
            ui.label(RichText::new(t!("simulé", "simulated")).small().color(theme::TEXT_FAINT()));
        }
    });
    if asking {
        let mut answer = None;
        ui.label(t!("Redémarrer Forgejo ? Les envois en cours seront coupés.", "Restart Forgejo? Uploads in progress will be cut off."));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(RichText::new(t!("Oui, redémarrer", "Yes, restart")).color(theme::DANGER())).clicked() {
                answer = Some(true);
            }
            if ui.button(t!("Annuler", "Cancel")).clicked() {
                answer = Some(false);
            }
        });
        if let Some(yes) = answer {
            ui.data_mut(|d| d.remove::<bool>(asked));
            if yes {
                server.data().last_action = None;
                server.action(FORGEJO_UNIT, Action::Restart);
            }
        }
        return;
    }
    ui.data_mut(|d| d.remove::<bool>(asked));

    egui::ScrollArea::vertical().id_salt("dash_forgejo").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let state = match f.service {
            _ if paused(f) => t!("En pause pour la sauvegarde", "Paused for the backup"),
            ServiceState::Active => t!("Actif", "Active"),
            ServiceState::Changing => t!("En cours de changement", "Changing"),
            ServiceState::Inactive => t!("Arrêté", "Stopped"),
            ServiceState::Failed => t!("En échec", "Failed"),
        };
        line(ui, t!("État", "Status"), state, stopped(f));
        line(ui, t!("Projets", "Projects"), &f.size.map(bytes).unwrap_or_else(|| t!("mesure en cours…", "measuring…").into()), false);
        let age = f.backup.age_s.map(|s| tf!("il y a {}", "{} ago", elapsed(s)));
        let (text, alert) = match (f.backup.state, age) {
            (BackupState::Running, _) => (t!("en cours…", "in progress…").to_string(), false),
            (BackupState::Done, Some(age)) => (age, late(f)),
            // Ce qui compte alors : l'âge de la dernière bonne copie.
            (BackupState::Failed, Some(age)) => (tf!("ratée · dernière bonne {age}", "failed · last good one {age}"), true),
            (BackupState::Failed, None) => (t!("ratée · aucune bonne copie", "failed · no good copy").into(), true),
            (BackupState::NotInstalled, _) => (t!("pas installée", "not installed").into(), true),
            (BackupState::Never | BackupState::Done, _) => (t!("jamais faite", "never done").into(), true),
        };
        line(ui, t!("Sauvegarde", "Backup"), &text, alert);
        if !f.backup.message.is_empty() {
            ui.label(RichText::new(&f.backup.message).small().color(theme::TEXT_MUTED()));
        }
        if let Some(r) = result {
            ui.add_space(6.0);
            let text = if r.ok { t!("Forgejo redémarré.", "Forgejo restarted.") } else { &r.message };
            if super::result_line(ui, r.ok, text) {
                server.data().last_action = None;
            }
        }
    });
}

/// Intitulé à gauche, valeur à droite, comme les lignes du stockage.
fn line(ui: &mut egui::Ui, label: &str, value: &str, alert: bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
    let font = egui::FontId::proportional(13.0);
    let label = ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, font.clone(), theme::TEXT());
    let mut job = egui::text::LayoutJob::simple_singleline(value.into(), font, if alert { theme::DANGER() } else { theme::TEXT_MUTED() });
    job.wrap = egui::text::TextWrapping::truncate_at_width((r.right() - label.right() - 12.0).max(0.0));
    let galley = ui.painter().layout_job(job);
    let cut = galley.elided;
    ui.painter().galley(egui::pos2(r.right() - galley.size().x, r.center().y - galley.size().y / 2.0), galley, theme::TEXT_MUTED());
    if cut {
        resp.on_hover_text(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nas_proto::Backup;

    #[test]
    fn alerts_and_pause() {
        crate::i18n::set(crate::i18n::Language::French);
        let f = |service, state, age_s| Forgejo { installed: true, service, backup: Backup { state, age_s, ..Default::default() }, ..Default::default() };
        use BackupState::*;
        use ServiceState::{Active, Inactive};
        for (f, expected) in [
            (f(Active, Done, Some(9 * 3600)), vec![]),
            (f(Active, Done, Some(LATE_S + 1)), vec!["Sauvegarde en retard"]),
            (f(Active, Failed, Some(60)), vec!["Sauvegarde ratée"]),
            (f(Active, Never, None), vec!["Projets pas sauvegardés"]),
            (f(ServiceState::Failed, NotInstalled, None), vec!["Forgejo arrêté", "Projets pas sauvegardés"]),
            // La sauvegarde l'arrête un instant : pas une panne.
            (f(Inactive, Running, Some(60)), vec![]),
            (f(Inactive, Done, Some(60)), vec!["Forgejo arrêté"]),
        ] {
            assert_eq!(alerts(&f), expected, "{f:?}");
        }
    }
}
