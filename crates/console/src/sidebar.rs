//! Barre de navigation verticale en forme de pilule, flottante à gauche (reprise de WorkTable) :
//! logo, onglets principaux, et pilule Réglages ancrée en bas.

use std::sync::Mutex;

use eframe::egui::{self, Color32, CornerRadius, Margin, Order, Painter, Pos2, Rect, Sense, Shadow, Stroke, vec2};

use crate::app::Tab;
use crate::liquid::Liquid;
use crate::theme;

const PILL_WIDTH: f32 = 56.0;
const BUTTON: f32 = 40.0;
const SCREEN_MARGIN: f32 = 16.0;

/// Onglets de la pilule du bas.
const BOTTOM: [Tab; 1] = [Tab::Settings];
/// Hauteur de la pilule du bas (boutons + espacement + marges).
const BOTTOM_H: f32 = BOTTOM.len() as f32 * BUTTON + (BOTTOM.len() as f32 - 1.0) * 8.0 + 16.0;

/// Affiche la barre principale et renvoie l'onglet cliqué.
pub fn show(ctx: &egui::Context, window: Rect, current: Tab) -> Option<Tab> {
    // Hauteur : logo + séparateur + boutons.
    let n = Tab::ALL.len() as f32;
    let inner_h = BUTTON + 17.0 + n * BUTTON + (n - 1.0) * 8.0;
    let pill_h = inner_h + 16.0;
    // Centrée, sans jamais chevaucher la pilule du bas.
    let max_y = window.bottom() - 2.0 * SCREEN_MARGIN - BOTTOM_H - pill_h;
    let y = (window.center().y - pill_h / 2.0).min(max_y).max(window.top() + ACCOUNT_TOP + ACCOUNT_H + SCREEN_MARGIN);
    let pos = Pos2::new(window.left() + SCREEN_MARGIN, y);

    let mut clicked = None;
    egui::Area::new(egui::Id::unique("nas_sidebar")).order(Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        pill_frame().show(ui, |ui| {
            ui.set_width(BUTTON);
            ui.spacing_mut().item_spacing.y = 8.0;

            // Logo : chaque clic le fait tourner (et trembler les panneaux).
            let (logo, logo_resp) = ui.allocate_exact_size(vec2(BUTTON, BUTTON), Sense::click());
            spinning_logo(ui, logo, logo_resp.clicked());

            // Séparateur
            let (sep, _) = ui.allocate_exact_size(vec2(BUTTON, 1.0), Sense::hover());
            ui.painter().hline(sep.x_range().shrink(8.0), sep.center().y, Stroke::new(1.0, theme::BORDER()));

            // La pastille de sélection s'écoule d'un onglet à l'autre.
            let mut hl = Liquid::begin(ui, "sidebar_nav");
            for tab in Tab::ALL {
                if nav_button(ui, tab, tab == current, &mut hl).clicked() {
                    clicked = Some(tab);
                }
            }
            hl.end(ui, theme::TEXT(), BUTTON / 2.0);
        });
    });
    clicked
}

/// Pilule Réglages, ancrée en bas à gauche. `dot` : pastille « mise à jour disponible » sur
/// Réglages (comme WorkTable). Renvoie l'onglet cliqué.
pub fn bottom_buttons(ctx: &egui::Context, window: Rect, current: Tab, dot: bool) -> Option<Tab> {
    let pos = Pos2::new(window.left() + SCREEN_MARGIN, window.bottom() - SCREEN_MARGIN - BOTTOM_H);
    let mut clicked = None;
    egui::Area::new(egui::Id::unique("nas_settings")).order(Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        pill_frame().show(ui, |ui| {
            ui.set_width(BUTTON);
            ui.spacing_mut().item_spacing.y = 8.0;
            let mut hl = Liquid::begin(ui, "sidebar_settings");
            let mut dot_rect = None;
            for tab in BOTTOM {
                let r = nav_button(ui, tab, tab == current, &mut hl);
                if r.clicked() {
                    clicked = Some(tab);
                }
                if tab == Tab::Settings && dot {
                    dot_rect = Some(r.rect);
                }
            }
            hl.end(ui, theme::TEXT(), BUTTON / 2.0);
            if let Some(r) = dot_rect {
                ui.painter().circle(r.right_top() + vec2(-5.0, 5.0), 5.0, theme::TODAY(), Stroke::new(1.5, theme::SIDEBAR_BG()));
            }
        });
    });
    clicked
}

/// Haut de la pilule Compte : à hauteur des en-têtes de page.
const ACCOUNT_TOP: f32 = 36.0;
/// Hauteur de la pilule Compte : un rond de la largeur des pilules.
const ACCOUNT_H: f32 = PILL_WIDTH;

/// Pilule « Compte », en haut à gauche, au premier plan (comme WorkTable) : image ronde dessinée
/// par `paint` (centre, rayon), pastille d'état `dot` en bas à droite. `open` : panneau Compte
/// ouvert (anneau). Renvoie `true` au clic.
pub fn account_button(ctx: &egui::Context, window: Rect, open: bool, paint: impl FnOnce(&Painter, Pos2, f32), dot: impl FnOnce(&Painter, Pos2)) -> bool {
    let pos = Pos2::new(window.left() + SCREEN_MARGIN, window.top() + ACCOUNT_TOP);
    let mut clicked = false;
    egui::Area::new(egui::Id::unique("nas_account")).order(Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        // L'image remplit toute la pastille (même taille et même ombre que les autres pilules).
        pill_frame().inner_margin(Margin::ZERO).show(ui, |ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(PILL_WIDTH, ACCOUNT_H), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(t!("Compte", "Account"));
            let phase = click_phase(ui, "account", resp.clicked());
            let press = 1.0 - 0.09 * (std::f32::consts::PI * phase.min(1.0)).sin().max(0.0) * (1.0 - phase).max(0.0).sqrt();
            paint(ui.painter(), rect.center(), PILL_WIDTH / 2.0 * press);
            let ring = if open {
                theme::TEXT()
            } else if resp.hovered() {
                theme::TEXT_MUTED()
            } else {
                theme::BORDER()
            };
            ui.painter().circle_stroke(rect.center(), PILL_WIDTH / 2.0 - 0.5, Stroke::new(if open { 2.0 } else { 1.0 }, ring));
            // Pastille d'état sur le bord, en bas à droite (45°).
            let at = rect.center() + vec2(1.0, 1.0) * (PILL_WIDTH / 2.0 - 4.0) * std::f32::consts::FRAC_1_SQRT_2;
            ui.painter().circle_filled(at, 7.0, theme::SIDEBAR_BG());
            dot(ui.painter(), at);
            clicked = resp.clicked();
        });
    });
    clicked
}

// --- Roue du logo (reprise de WorkTable) ---------------------------------------------------

/// Rotation du logo : chaque clic l'accélère et le fait grossir (effet élastique), puis il
/// freine doucement et revient à sa position et à sa taille d'origine.
#[derive(Default)]
struct Spin {
    angle: f32,
    vel: f32,
    scale: f32,
    scale_vel: f32,
}

static SPIN: Mutex<Option<Spin>> = Mutex::new(None);

/// Intensité de la rotation du logo (0 = immobile ; ~1 après quelques clics, plus au-delà) :
/// les panneaux tremblent d'autant plus fort que la roue tourne vite.
pub fn spin_intensity() -> f32 {
    SPIN.lock().ok().and_then(|g| g.as_ref().map(|s| s.vel.abs() / 30.0)).unwrap_or(0.0)
}

fn spinning_logo(ui: &mut egui::Ui, cell: Rect, clicked: bool) {
    use std::f32::consts::TAU;
    let dt = ui.input(|i| i.stable_dt).clamp(0.0, 1.0 / 30.0);
    let mut guard = SPIN.lock().unwrap_or_else(|e| e.into_inner());
    let s = guard.get_or_insert_with(|| Spin { scale: 1.0, ..Default::default() });
    if clicked {
        // Plus on clique, plus il tourne vite (impulsion croissante) et plus il grossit.
        s.vel += 8.0 + s.vel * 0.4;
        s.scale_vel += 3.0;
    }
    // Freinage doux, puis retour à l'endroit (tour complet le plus proche) quand il ralentit.
    s.vel *= (-dt).exp();
    let target = (s.angle / TAU).round() * TAU;
    if s.vel.abs() < 3.0 {
        s.vel += (25.0 * (target - s.angle) - 7.0 * s.vel) * dt;
    }
    s.angle += s.vel * dt;
    // Taille : suit la vitesse, avec un ressort qui rebondit (élastique).
    let goal = 1.0 + (s.vel.abs() / 25.0).min(0.7);
    s.scale_vel += (160.0 * (goal - s.scale) - 10.0 * s.scale_vel) * dt;
    s.scale += s.scale_vel * dt;
    let resting = s.vel.abs() < 0.02 && (s.angle - target).abs() < 0.002 && (s.scale - 1.0).abs() < 0.001 && s.scale_vel.abs() < 0.01;
    if resting {
        *s = Spin { scale: 1.0, ..Default::default() };
        paint_logo(ui.painter(), Rect::from_center_size(cell.center(), vec2(28.0, 28.0)), theme::TEXT());
        return;
    }
    ui.ctx().request_repaint();
    // Au-dessus du reste de la barre pendant qu'il est agrandi. WorkTable fait tourner une image ;
    // ici le logo vectoriel est tourné point par point (même rendu, sans fichier image).
    let p = ui.ctx().layer_painter(egui::LayerId::new(Order::Tooltip, egui::Id::unique("nas_logo_spin")));
    paint_logo_rotated(&p, cell.center(), 28.0 * s.scale, s.angle, theme::TEXT());
}

// Logo : cerveau vu de dessus, mêmes tracés que assets/logo.svg (dessin de 256, courbes de Bézier
// cubiques : point de départ puis trois points par courbe). La moitié droite est le miroir de la
// gauche autour de x = 128.

/// Contour de l'hémisphère gauche (trait de 15).
const HEMISPHERE: &[(f32, f32)] = &[
    (128.0, 82.0),
    (112.0, 66.0),
    (86.0, 70.0),
    (82.0, 90.0),
    (66.0, 96.0),
    (64.0, 118.0),
    (74.0, 130.0),
    (64.0, 146.0),
    (70.0, 168.0),
    (86.0, 174.0),
    (88.0, 196.0),
    (112.0, 204.0),
    (128.0, 192.0),
];
/// Fissure entre les deux hémisphères (trait de 12).
const FISSURE: &[(f32, f32)] = &[(128.0, 82.0), (128.0, 118.0), (128.0, 156.0), (128.0, 192.0)];
/// Plis de l'hémisphère gauche (traits de 12).
const PLI_HAUT: &[(f32, f32)] = &[(82.0, 91.0), (90.0, 100.0), (102.0, 101.0), (108.0, 94.0)];
const PLI_MILIEU: &[(f32, f32)] = &[(75.0, 130.0), (88.0, 133.0), (102.0, 126.0), (104.0, 113.0)];
const PLI_BAS: &[(f32, f32)] = &[(128.0, 138.0), (114.0, 136.0), (102.0, 144.0), (102.0, 156.0)];

/// Tracé du logo : points, épaisseur, en miroir.
type Trace = (&'static [(f32, f32)], f32, bool);

const TRACES: &[Trace] = &[
    (HEMISPHERE, 15.0, false),
    (HEMISPHERE, 15.0, true),
    (FISSURE, 12.0, false),
    (PLI_HAUT, 12.0, false),
    (PLI_HAUT, 12.0, true),
    (PLI_MILIEU, 12.0, false),
    (PLI_MILIEU, 12.0, true),
    (PLI_BAS, 12.0, false),
    (PLI_BAS, 12.0, true),
];

/// Côté du carré qui contient la forme, traits compris, et son centre, dans le dessin de 256.
const LOGO_SIDE: f32 = 142.0;
const LOGO_CENTER: (f32, f32) = (128.0, 135.0);

/// Dessine le cerveau, d'une couleur, centré sur `center`, de côté `size`, tourné de `angle`.
fn paint_brain(p: &Painter, center: Pos2, size: f32, angle: f32, color: Color32) {
    let k = size / LOGO_SIDE;
    let rot = egui::emath::Rot2::from_angle(angle);
    for &(trace, epaisseur, miroir) in TRACES {
        let at = |(x, y): (f32, f32)| {
            let x = if miroir { 256.0 - x } else { x };
            center + rot * vec2((x - LOGO_CENTER.0) * k, (y - LOGO_CENTER.1) * k)
        };
        let stroke = Stroke::new(epaisseur * k, color);
        let mut points = vec![at(trace[0])];
        for i in (0..trace.len() - 1).step_by(3) {
            let courbe = [at(trace[i]), at(trace[i + 1]), at(trace[i + 2]), at(trace[i + 3])];
            let b = egui::epaint::CubicBezierShape::from_points_stroke(courbe, false, Color32::TRANSPARENT, stroke);
            points.extend(b.flatten(Some(0.05)).into_iter().skip(1));
        }
        // Bouts ronds (egui n'en a pas : un disque à chaque bout).
        for bout in [points[0], points[points.len() - 1]] {
            p.circle_filled(bout, stroke.width / 2.0, color);
        }
        p.add(egui::Shape::line(points, stroke));
    }
}

/// Même tracé que `paint_logo`, tourné de `angle` autour de `center`.
fn paint_logo_rotated(p: &Painter, center: Pos2, size: f32, angle: f32, color: Color32) {
    paint_brain(p, center, size, angle, color);
}

/// Logo de l'app, dessiné en vectoriel : cerveau vu de dessus (deux hémisphères, fissure, plis).
pub fn paint_logo(p: &Painter, r: Rect, color: Color32) {
    paint_brain(p, r.center(), r.width(), 0.0, color);
}

fn nav_button(ui: &mut egui::Ui, tab: Tab, active: bool, hl: &mut Liquid) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(BUTTON, BUTTON), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tab.label());
    if active {
        hl.target(rect, tab.key());
    }
    let phase = click_phase(ui, tab.key(), resp.clicked());
    let zoom = magnify(ui, tab.key(), rect);
    paint_button(ui, rect, &resp, hl.coverage(rect), zoom, phase, |p, r, c, a| draw_icon(p, r, tab, c, a));
    resp
}

// --- Effets : animation au clic, loupe façon Dock macOS --------------------------

/// Durée de l'animation de clic d'une icône.
const CLICK_ANIM: f64 = 0.43;
/// Durée de la transition de survol (loupe).
const HOVER_ANIM: f32 = 0.08;

/// Avancement (0 → 1) de l'animation de clic de l'icône `key` ; 1 = au repos.
fn click_phase(ui: &egui::Ui, key: &str, clicked: bool) -> f32 {
    let id = egui::Id::unique(("nas_icon_click", key));
    let now = ui.input(|i| i.time);
    if clicked {
        ui.ctx().data_mut(|d| d.insert_temp(id, now));
    }
    let Some(start) = ui.ctx().data(|d| d.get_temp::<f64>(id)) else { return 1.0 };
    let a = ((now - start) / CLICK_ANIM) as f32;
    if a < 1.0 {
        ui.ctx().request_repaint();
        a.max(0.0)
    } else {
        1.0
    }
}

/// Loupe façon Dock macOS, limitée à l'icône survolée.
fn magnify(ui: &egui::Ui, key: &str, rect: Rect) -> f32 {
    const MAX: f32 = 0.42;
    let hovered = ui.ctx().pointer_hover_pos().is_some_and(|p| rect.contains(p));
    let target = if hovered { MAX } else { 0.0 };
    1.0 + ui.ctx().animate_value_with_time(egui::Id::unique(("nas_icon_zoom", key)), target, HOVER_ANIM)
}

fn pill_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::SIDEBAR_BG())
        .stroke(Stroke::new(1.0, theme::BORDER()))
        .corner_radius(CornerRadius::same((PILL_WIDTH / 2.0) as u8))
        .inner_margin(Margin::same(8))
        .shadow(Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(140) })
}

fn paint_button(ui: &egui::Ui, rect: Rect, resp: &egui::Response, coverage: f32, zoom: f32, phase: f32, icon: impl FnOnce(&Painter, Rect, Color32, f32)) {
    // `coverage` : part du bouton recouverte par la pastille liquide (l'icône s'inverse).
    let base = if resp.hovered() { theme::TEXT() } else { theme::TEXT_MUTED() };
    let fg = theme::blend(base, theme::BG(), coverage.clamp(0.0, 1.0));
    let painter = ui.painter();
    if resp.hovered() && coverage < 0.5 {
        painter.rect_filled(rect, CornerRadius::same((BUTTON / 2.0) as u8), theme::SURFACE_HI());
    }
    // Petit « enfoncement » au clic, puis loupe : l'icône grossit sur place.
    let press = 1.0 - 0.09 * (std::f32::consts::PI * phase.min(1.0)).sin().max(0.0) * (1.0 - phase).max(0.0).sqrt();
    let size = 18.0 * zoom * press;
    icon(painter, Rect::from_center_size(rect.center(), vec2(size, size)), fg, phase);
}

/// Lissage « ease in-out » pour les animations d'icônes.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Enveloppe aller-retour : 0 → 1 → 0.
fn bump(t: f32) -> f32 {
    (std::f32::consts::PI * t.clamp(0.0, 1.0)).sin()
}

/// Engrenage : au clic, il tourne d'un huitième de tour.
fn draw_gear(p: &Painter, r: Rect, c: Color32, phase: f32) {
    let center = r.center();
    let rad = r.width() / 2.0;
    let spin = ease(phase) * std::f32::consts::FRAC_PI_8;
    p.circle_stroke(center, rad * 0.62, Stroke::new(1.6, c));
    p.circle_stroke(center, rad * 0.24, Stroke::new(1.6, c));
    for i in 0..8 {
        let a = spin + i as f32 * std::f32::consts::TAU / 8.0;
        let d = vec2(a.cos(), a.sin());
        p.line_segment([center + d * rad * 0.62, center + d * rad], Stroke::new(2.6, c));
    }
}

/// Icônes vectorielles ; `phase` (0 → 1) anime l'icône juste après un clic :
/// tableau de bord = les tuiles s'écartent, services = les voyants s'allument tour à tour,
/// sites = le globe tourne,
/// journaux = le curseur clignote, fichiers = le rabat s'entrouvre, réglages = l'engrenage tourne.
pub fn draw_icon(p: &Painter, r: Rect, tab: Tab, c: Color32, phase: f32) {
    let w = (r.width() / 18.0).max(0.5);
    let s = Stroke::new(1.6 * w.sqrt(), c);
    let k = CornerRadius::same(2);
    match tab {
        Tab::Settings => draw_gear(p, r, c, phase),
        Tab::Dashboard => {
            let g = 3.0 * w;
            let side = (r.width() - g) / 2.0;
            for (n, (i, j)) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
                let spread = bump((phase - n as f32 * 0.08) / 0.75) * 1.6 * w;
                let dir = vec2(i * 2.0 - 1.0, j * 2.0 - 1.0);
                let min = r.min + vec2(i * (side + g), j * (side + g)) + dir * spread;
                p.rect_stroke(Rect::from_min_size(min, vec2(side, side)), k, s, egui::StrokeKind::Inside);
            }
        }
        Tab::Services => {
            // Baie de serveur : trois tiroirs, un voyant chacun.
            let g = 2.0 * w;
            let h = (r.height() - 2.0 * g) / 3.0;
            for i in 0..3 {
                let row = Rect::from_min_size(r.min + vec2(0.0, i as f32 * (h + g)), vec2(r.width(), h));
                p.rect_stroke(row, k, s, egui::StrokeKind::Inside);
                let dot = Pos2::new(row.left() + 3.2 * w, row.center().y);
                let lit = bump((phase - i as f32 * 0.18) / 0.5);
                p.circle_filled(dot, 1.1 * w * (1.0 + 0.5 * lit), c);
                p.line_segment(
                    [Pos2::new(row.left() + 6.5 * w, row.center().y), Pos2::new(row.right() - 3.0 * w, row.center().y)],
                    Stroke::new(1.2 * w.sqrt(), c.gamma_multiply(0.7)),
                );
            }
        }
        Tab::Sites => {
            // Globe : contour, équateur, méridien et parallèles ; au clic, le méridien fait un tour.
            let o = r.center();
            let rad = r.width() / 2.0 - 0.5 * w;
            p.circle_stroke(o, rad, s);
            let turn = (ease(phase) * std::f32::consts::TAU).cos();
            let mer: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 24.0 - 0.5);
                    o + vec2(rad * 0.45 * a.cos() * turn, rad * a.sin())
                })
                .collect();
            p.add(egui::Shape::line(mer, s));
            p.line_segment([o - vec2(rad, 0.0), o + vec2(rad, 0.0)], s);
            let thin = Stroke::new(1.2 * w.sqrt(), c.gamma_multiply(0.7));
            for dy in [-0.5f32, 0.5] {
                let half = rad * (1.0 - dy * dy).sqrt();
                p.line_segment([o + vec2(-half, dy * rad), o + vec2(half, dy * rad)], thin);
            }
        }
        Tab::Sync => {
            // Deux flèches en cercle (synchronisation) ; au clic, elles font un tour.
            let o = r.center();
            let rad = r.width() / 2.0 - 1.5 * w;
            let turn = ease(phase) * std::f32::consts::TAU;
            for half in [0.0f32, std::f32::consts::PI] {
                let start = half + turn + 0.35;
                let arc: Vec<Pos2> = (0..=16).map(|i| o + egui::Vec2::angled(start + i as f32 / 16.0 * 2.3) * rad).collect();
                let tip = *arc.last().expect("arc non vide");
                let dir = egui::Vec2::angled(start + 2.3 + std::f32::consts::FRAC_PI_2);
                let side = egui::Vec2::angled(start + 2.3);
                let head = 2.6 * w;
                p.add(egui::Shape::line(arc, s));
                p.add(egui::Shape::line(vec![tip - dir * head + side * head, tip, tip - dir * head - side * head], s));
            }
        }
        Tab::Logs => {
            // Terminal : cadre, invite « > » et curseur « _ ».
            let frame = r.shrink(0.5 * w);
            p.rect_stroke(frame, CornerRadius::same((4.0 * w) as u8), s, egui::StrokeKind::Inside);
            let a = frame.left_top() + vec2(4.0 * w, 5.0 * w);
            let thick = Stroke::new(2.0 * w.sqrt(), c);
            p.add(egui::Shape::line(vec![a, a + vec2(3.2 * w, 3.0 * w), a + vec2(0.0, 6.0 * w)], thick));
            // Curseur : il s'efface puis réapparaît au clic.
            let blink = 1.0 - bump(phase * 2.0 % 1.0) * if phase < 1.0 { 1.0 } else { 0.0 };
            let y = a.y + 6.0 * w;
            p.line_segment([Pos2::new(a.x + 5.5 * w, y), Pos2::new(a.x + 10.0 * w, y)], Stroke::new(2.0 * w.sqrt(), c.gamma_multiply(blink)));
        }
        Tab::Files => {
            // Dossier ; au clic, le rabat avant s'entrouvre.
            let tab_w = r.width() * 0.42;
            let back = Rect::from_min_max(r.min + vec2(0.0, 3.0 * w), r.max - vec2(0.0, 1.0 * w));
            let tab_top = back.top() - 2.5 * w;
            p.add(egui::Shape::line(
                vec![
                    Pos2::new(back.left(), back.top() + 2.0 * w),
                    Pos2::new(back.left(), tab_top),
                    Pos2::new(back.left() + tab_w - 2.0 * w, tab_top),
                    Pos2::new(back.left() + tab_w, back.top()),
                    Pos2::new(back.right(), back.top()),
                    Pos2::new(back.right(), back.top() + 3.0 * w),
                ],
                s,
            ));
            let lift = bump(phase) * 1.6 * w;
            let front = Rect::from_min_max(Pos2::new(back.left(), back.top() + 3.5 * w - lift), back.max);
            p.rect_stroke(front, k, s, egui::StrokeKind::Inside);
        }
    }
}
