//! Boucle principale : onglet ouvert, barre latérale, barre de titre, réglages.

use eframe::egui::{self, Margin};

use crate::prefs::Prefs;
use crate::server::Server;
use crate::{sidebar, tabs, theme, titlebar, widgets};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Services,
    Sites,
    Sync,
    Logs,
    Files,
    Settings,
}

impl Tab {
    /// Onglets de la barre principale (Réglages a sa pilule en bas à gauche).
    pub const ALL: [Tab; 6] = [Tab::Dashboard, Tab::Services, Tab::Sites, Tab::Sync, Tab::Logs, Tab::Files];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Dashboard => t!("Tableau de bord", "Dashboard"),
            Tab::Services => "Services",
            Tab::Sites => "Sites",
            Tab::Sync => "Synchro",
            Tab::Logs => t!("Journaux", "Logs"),
            Tab::Files => t!("Fichiers", "Files"),
            Tab::Settings => t!("Réglages", "Settings"),
        }
    }

    /// Identifiant stable (indépendant de la langue) pour les animations.
    pub fn key(self) -> &'static str {
        match self {
            Tab::Dashboard => "dashboard",
            Tab::Services => "services",
            Tab::Sites => "sites",
            Tab::Sync => "sync",
            Tab::Logs => "logs",
            Tab::Files => "files",
            Tab::Settings => "settings",
        }
    }
}

pub struct NasApp {
    current: Tab,
    prefs: Prefs,
    /// Réglages modifiés, pas encore enregistrés : enregistrés quand l'édition est finie (pas à
    /// chaque image pendant le glisser d'un curseur), comme dans WorkTable.
    prefs_dirty: Option<std::time::Instant>,
    server: Server,
    /// Clé d'accès de l'agent (coffre de mots de passe du système, pas `prefs.json`).
    key: String,
    /// Erreur à l'enregistrement de la clé.
    key_error: Option<String>,
    /// Panneau Compte (paramètres du serveur et de l'accès à l'agent).
    account: crate::account_panel::AccountPanel,
    /// Panneau Réglages (clic sur la pilule ⚙️).
    settings: tabs::settings::SettingsPanel,
    /// Matière de la fenêtre principale pendant que l'app tourne (synchro, flou du système, fond d'écran).
    matiere: crate::matiere::Matiere,
    /// Mises à jour de la console (versions publiées sur GitHub).
    update: crate::update::Updater,
    services: tabs::services::State,
    sites: tabs::sites::State,
    sync: tabs::sync::State,
    files: tabs::files::State,
    logs: tabs::logs::State,
    /// Position et taille données à la fenêtre de l'explorateur à son ouverture (relues des
    /// réglages une fois, pour ne pas lutter contre l'utilisateur qui la déplace).
    float_rect: Option<[f32; 4]>,
    /// Onglets de l'explorateur détachés, chacun dans sa fenêtre.
    detached: Vec<Detached>,
    next_detached: u64,
}

/// Fenêtre d'un onglet détaché.
struct Detached {
    id: u64,
    files: tabs::files::State,
    /// Coin haut gauche à l'ouverture (écran).
    pos: egui::Pos2,
    on_top: bool,
}

impl NasApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let prefs = Prefs::load();
        crate::i18n::set(prefs.language);
        theme::set_theme(ctx, prefs.theme);
        theme::set_fonts(ctx, &prefs.fonts);
        let key = crate::secret::load();
        let server = Server::start(ctx, &prefs.agent_addr, &key);
        // Nouvelle version cherchée au lancement (pastille sur Réglages si elle existe).
        let update = crate::update::Updater::default();
        update.check(ctx);
        NasApp {
            current: Tab::Dashboard,
            prefs,
            prefs_dirty: None,
            server,
            key,
            key_error: None,
            account: Default::default(),
            settings: Default::default(),
            matiere: Default::default(),
            update,
            services: Default::default(),
            sites: Default::default(),
            sync: Default::default(),
            files: Default::default(),
            logs: Default::default(),
            float_rect: None,
            detached: Vec::new(),
            next_detached: 0,
        }
    }

    /// Onglet détaché : nouvelle fenêtre.
    fn detach(&mut self, out: tabs::files::Out) {
        if let Some((files, pos)) = out.detach {
            self.next_detached += 1;
            self.detached.push(Detached { id: self.next_detached, files, pos, on_top: false });
        }
    }

    /// Fenêtres des onglets détachés ; fermer l'une ramène son onglet dans l'explorateur.
    fn detached_windows(&mut self, ctx: &egui::Context, link: &crate::server::Link) {
        let addr = self.prefs.agent_addr.clone();
        let mut closed = Vec::new();
        let mut new = Vec::new();
        for (i, d) in self.detached.iter_mut().enumerate() {
            let level = if d.on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
            let title = format!("{} — NAS", d.files.title());
            let builder = egui::ViewportBuilder::default()
                .with_title(&title)
                .with_position(d.pos)
                .with_inner_size([1000.0, 660.0])
                .with_min_inner_size([720.0, 480.0])
                .with_decorations(titlebar::system_frame())
                .with_transparent(true)
                .with_window_level(level);
            let (server, prefs, matiere) = (&self.server, &mut self.prefs, &self.matiere);
            ctx.show_viewport_immediate(egui::ViewportId::from_hash_of(("nas_files_tab", d.id)), builder, |ui, _class| {
                let ctx = ui.ctx().clone();
                let window = ui.max_rect();
                titlebar::sync_system_frame(&ctx);
                let margin = Margin { left: 16, right: 16, top: (titlebar::HEIGHT + 6.0) as i8, bottom: 16 };
                // Matière de l'app : teinte et aquarelle ; pas de flou du système (fenêtre native inaccessible).
                matiere.peindre(&ctx, ui.painter(), window, titlebar::window_corner(&ctx), &prefs.matiere);
                let bg = egui::Frame::new().corner_radius(titlebar::window_corner(&ctx)).stroke(titlebar::window_stroke(&ctx));
                egui::CentralPanel::no_frame().frame(bg.inner_margin(margin)).show(ui, |ui| {
                    new.push(tabs::files::show(ui, &mut d.files, server, link, &addr, prefs, true));
                });
                titlebar::show_float(&ctx, window, &title, &mut d.on_top);
                if ctx.input(|i| i.viewport().close_requested()) {
                    closed.push(i);
                }
            });
        }
        for i in closed.into_iter().rev() {
            let d = self.detached.remove(i);
            self.files.adopt(d.files);
        }
        for out in new {
            self.detach(out);
        }
    }

    /// Fenêtre volante de l'explorateur : vraie fenêtre du système, même barre de titre maison,
    /// épingle « toujours au premier plan ». La fermer ramène l'explorateur dans la console.
    fn files_window(&mut self, ctx: &egui::Context, link: &crate::server::Link) {
        let rect = *self.float_rect.get_or_insert_with(|| self.prefs.files_window.unwrap_or([120.0, 120.0, 1100.0, 720.0]));
        let level = if self.prefs.files_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
        let builder = egui::ViewportBuilder::default()
            .with_title(t!("Fichiers — NAS", "Files — NAS"))
            .with_position([rect[0], rect[1]])
            .with_inner_size([rect[2], rect[3]])
            .with_min_inner_size([720.0, 480.0])
            .with_decorations(titlebar::system_frame())
            .with_transparent(true)
            .with_window_level(level);
        let addr = self.prefs.agent_addr.clone();
        let (files, server, prefs, matiere) = (&mut self.files, &self.server, &mut self.prefs, &self.matiere);
        let mut detach = None;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("nas_files_window"), builder, |ui, _class| {
            let ctx = ui.ctx().clone();
            let window = ui.max_rect();
            titlebar::sync_system_frame(&ctx);
            let margin = Margin { left: 16, right: 16, top: (titlebar::HEIGHT + 6.0) as i8, bottom: 16 };
            let mut back = false;
            // Matière de l'app : teinte et aquarelle ; pas de flou du système (fenêtre native inaccessible).
            matiere.peindre(&ctx, ui.painter(), window, titlebar::window_corner(&ctx), &prefs.matiere);
            let bg = egui::Frame::new().corner_radius(titlebar::window_corner(&ctx)).stroke(titlebar::window_stroke(&ctx));
            egui::CentralPanel::no_frame().frame(bg.inner_margin(margin)).show(ui, |ui| {
                let out = tabs::files::show(ui, files, server, link, &addr, prefs, true);
                back = out.toggle_float;
                detach = out.detach;
            });
            titlebar::show_float(&ctx, window, t!("Fichiers — NAS", "Files — NAS"), &mut prefs.files_on_top);
            // Position et taille retenues pour la prochaine fois.
            if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
                let now = Some([r.left(), r.top(), r.width(), r.height()]);
                if prefs.files_window != now && !ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
                    prefs.files_window = now;
                }
            }
            if back || ctx.input(|i| i.viewport().close_requested()) {
                prefs.files_floating = false;
            }
        });
        self.detach(tabs::files::Out { toggle_float: false, detach });
    }
}

impl eframe::App for NasApp {
    /// Fond transparent : les coins arrondis du style macOS Custom laissent voir le bureau (la
    /// fenêtre est sinon entièrement recouverte par l'interface).
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    /// Fermeture : dernier enregistrement des réglages.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.prefs_dirty.take().is_some() {
            self.prefs.save();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let window = ui.max_rect();
        crate::liquid::set_settings(ui.ctx(), self.prefs.animation);
        titlebar::apply_system_frame(ui.ctx(), self.prefs.system_frame);
        titlebar::set_mac_style(self.prefs.window_style == crate::prefs::WindowStyle::MacCustom);
        let before = self.prefs.clone();
        let key_before = self.key.clone();
        let link = self.server.link();

        // L'onglet ouvert occupe toute la fenêtre ; la marge gauche réserve la place de la barre flottante.
        let margin = Margin { left: theme::CONTENT_LEFT_INSET, right: 32, top: 36, bottom: 32 };
        let mut open_logs = None;
        // Fond : matière de la fenêtre (règle 13), peinte sous le contenu. Coins arrondis et contour en style
        // de fenêtre macOS Custom.
        self.matiere.update(ui.ctx(), frame, &self.prefs.matiere);
        self.matiere.peindre(ui.ctx(), ui.painter(), window, titlebar::window_corner(ui.ctx()), &self.prefs.matiere);
        let bg = egui::Frame::new().corner_radius(titlebar::window_corner(ui.ctx())).stroke(titlebar::window_stroke(ui.ctx()));
        egui::CentralPanel::no_frame().frame(bg.inner_margin(margin)).show(ui, |ui| match self.current {
            Tab::Dashboard => tabs::dashboard::show(ui, &link, &self.prefs.agent_addr, &self.server),
            Tab::Services => open_logs = tabs::services::show(ui, &mut self.services, &self.server, &link, &self.prefs.agent_addr),
            Tab::Sites => open_logs = tabs::sites::show(ui, &mut self.sites, &self.server, &link, &self.prefs.agent_addr),
            Tab::Sync => tabs::sync::show(ui, &mut self.sync, &self.server, &link, &self.prefs.agent_addr),
            Tab::Logs => tabs::logs::show(ui, &mut self.logs, &self.server, &link, &self.prefs.agent_addr),
            Tab::Files if self.prefs.files_floating => {
                // Explorateur détaché : on le signale, avec de quoi le ramener.
                tabs::header(ui, t!("Stockage", "Storage"), t!("Fichiers", "Files"), "", false);
                ui.add_space(80.0);
                widgets::empty_state(ui, t!("Explorateur ouvert dans une fenêtre séparée", "Explorer open in a separate window"), "");
                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    if ui.button(t!("Ramener ici", "Bring back here")).clicked() {
                        self.prefs.files_floating = false;
                    }
                });
            }
            Tab::Files => {
                let addr = self.prefs.agent_addr.clone();
                let out = tabs::files::show(ui, &mut self.files, &self.server, &link, &addr, &mut self.prefs, false);
                if out.toggle_float {
                    self.prefs.files_floating = true;
                    self.float_rect = None;
                }
                self.detach(out);
            }
            // Les Réglages sont un panneau superposé (pilule ⚙️), jamais l'onglet affiché.
            Tab::Settings => {}
        });
        // « Journal » cliqué sur un service : ouvre son journal.
        if let Some(unit) = open_logs {
            self.logs.unit = Some(unit);
            self.current = Tab::Logs;
        }

        // Barre latérale et pilule du bas, au premier plan.
        // ⚙️ ouvre ou ferme le panneau Réglages (pas un onglet).
        match sidebar::show(ui.ctx(), window, self.current).or(sidebar::bottom_buttons(ui.ctx(), window, self.current, self.update.badge())) {
            Some(Tab::Settings) => self.settings.toggle(ui.ctx()),
            Some(t) => self.current = t,
            None => {}
        }
        // Pastille Compte : initiales du nom déclaré par l'agent, pastille d'état de la liaison.
        let name = self.account.name(&link).to_string();
        let open = self.account.is_open();
        if sidebar::account_button(ui.ctx(), window, open, |p, c, r| crate::account_panel::paint_identity(p, c, r, &name), |p, c| crate::account_panel::paint_dot(p, c, &link)) {
            self.account.toggle(ui.ctx(), &self.prefs, &self.key);
        }
        self.account.show(ui.ctx(), &mut self.prefs, &mut self.key, self.key_error.as_deref(), &link, &self.server);
        self.settings.show(ui.ctx(), &mut self.prefs, &self.update, &self.matiere);
        titlebar::show(ui.ctx(), window);
        if self.prefs.files_floating {
            self.files_window(ui.ctx(), &link);
        }
        self.detached_windows(ui.ctx(), &link);
        // Onglets retrouvés au prochain lancement, y compris ceux des fenêtres détachées.
        if self.files.restored() && !self.detached.is_empty() {
            let mut places = self.files.places();
            places.extend(self.detached.iter().flat_map(|d| d.files.places()));
            if self.prefs.files_tabs != places {
                self.prefs.files_tabs = places;
            }
        }

        // Réglages modifiés : appliqués tout de suite, puis enregistrés.
        if self.prefs != before {
            if self.prefs.theme != before.theme {
                theme::set_theme(ui.ctx(), self.prefs.theme);
            }
            if self.prefs.fonts != before.fonts {
                theme::set_fonts(ui.ctx(), &self.prefs.fonts);
            }
            crate::i18n::set(self.prefs.language);
            self.server.set_target(&self.prefs.agent_addr, &self.key);
            self.prefs_dirty = Some(std::time::Instant::now());
        }
        if let Some(t) = self.prefs_dirty {
            if t.elapsed() >= std::time::Duration::from_millis(500) {
                self.prefs_dirty = None;
                self.prefs.save();
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
        if self.key != key_before {
            self.server.set_target(&self.prefs.agent_addr, &self.key);
            self.key_error = crate::secret::save(self.key.trim()).err();
        }
    }
}
