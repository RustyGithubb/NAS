//! NAS — console : pilotage du serveur depuis Windows ou Linux.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod i18n;
mod account_panel;
mod app;
#[cfg(target_os = "linux")]
mod desktop_icon;
mod drives;
mod icons;
mod instance;
mod liquid;
mod matiere;
#[cfg(windows)]
mod ole_drag;
mod overlay;
mod prefs;
mod preview;
mod secret;
mod server;
mod sidebar;
mod tabs;
mod theme;
mod titlebar;
mod update;
mod widgets;

const LOGO: &[u8] = include_bytes!("../assets/logo.png");

fn main() -> eframe::Result<()> {
    // Déjà ouverte : elle revient au premier plan au lieu d'en ouvrir une deuxième.
    if !instance::single_instance() {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    desktop_icon::refresh(LOGO);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("NAS")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([820.0, 540.0])
            // Tampon d'image avec transparence : coins arrondis du style macOS Custom.
            .with_transparent(true)
            // Pas de barre de titre Windows : l'app dessine la sienne (déplacement, boutons, bords).
            // Option « Fusionner avec le système » : cadre du système rétabli au chargement des
            // préférences (`titlebar::apply_system_frame`).
            .with_decorations(false)
            // Icône de la fenêtre et de la barre des tâches (logo de la barre latérale).
            .with_icon(eframe::icon_data::from_png_bytes(LOGO).unwrap_or_default())
            // Linux : identifiant de la fenêtre, relié au lanceur NAS.desktop (installer/install-linux.sh).
            .with_app_id("NAS"),
        renderer: eframe::Renderer::Glow,
        // Linux : X11 (XWayland sous Wayland), comme WorkTable : sous Wayland, la barre de titre de
        // l'app (déplacement), le dépôt de fichiers et la saisie sont peu fiables. Sans X11
        // (`DISPLAY` absent) ou avec `NAS_WAYLAND=1`, winit choisit seul.
        #[cfg(target_os = "linux")]
        event_loop_builder: (std::env::var_os("NAS_WAYLAND").is_none() && std::env::var_os("DISPLAY").is_some()).then(|| {
            Box::new(|b: &mut winit::event_loop::EventLoopBuilder<eframe::UserEvent>| {
                use winit::platform::x11::EventLoopBuilderExtX11;
                b.with_x11();
            }) as eframe::EventLoopBuilderHook
        }),
        ..Default::default()
    };
    eframe::run_native(
        "NAS",
        options,
        Box::new(|cc| {
            instance::start(cc);
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::NasApp::new(&cc.egui_ctx)))
        }),
    )
}
