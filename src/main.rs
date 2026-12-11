use eframe::egui;
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use serde::Deserialize;

const API_BASE: &str = "http://vamk.net:33034";

// ---------------- API DATA MODELS ----------------

#[derive(Deserialize, Debug, Clone)]
struct HealthResponse {
    status: String,
    container: String,
}

#[derive(Deserialize, Debug, Clone)]
struct CustomerSummary {
    customer_id: String,
    org_name: String,
    support_email: String,
    site: String,
}

#[derive(Deserialize, Debug, Clone)]
struct CustomersListResponse {
    customers: Vec<CustomerSummary>,
}

#[derive(Deserialize, Debug, Clone)]
struct LaptopRecord {
    device_id: String,
    #[allow(dead_code)]
    customer_id: String,
    manufacturer: String,
    model: String,
    serial_number: String,
    os: String,
    site: String,
    status: String,
}

#[derive(Deserialize, Debug, Clone)]
struct AgreementRecord {
    agreement_id: String,
    title: String,
    valid_from: String,
    valid_to: String,
    pdf_url: String,
}

#[derive(Deserialize, Debug, Clone)]
struct TicketRecord {
    ticket_id: String,
    device_id: Option<String>,
    date_opened: String,
    title: String,
    problem_description: String,
    status: String,
    resolution: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
struct CustomerDetail {
    customer_id: String,
    org_name: String,
    support_email: String,
    site: String,
    laptops: Vec<LaptopRecord>,
    agreements: Vec<AgreementRecord>,
    tickets: Vec<TicketRecord>,
}

#[derive(Deserialize, Debug, Clone)]
struct LaptopDetail {
    device_id: String,
    customer_id: String,
    manufacturer: String,
    model: String,
    serial_number: String,
    os: String,
    site: String,
    status: String,
    org_name: String,
    support_email: String,
    tickets: Vec<TicketRecord>,
}

#[derive(Deserialize, Debug, Clone)]
struct GuideSummary {
    guide_id: i64,
    title: String,
    version: String,
}

#[derive(Deserialize, Debug, Clone)]
struct GuidesListResponse {
    guides: Vec<GuideSummary>,
}

#[derive(Deserialize, Debug, Clone)]
struct GuideDetail {
    title: String,
    content_md: String,
    version: String,
}

#[derive(Deserialize, Debug, Clone)]
struct AskSource {
    #[serde(rename = "type")]
    source_type: String,
    label: String,
    url: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
struct AskResponse {
    answer: String,
    sources: Vec<AskSource>,
}

// ---------------- THEME & DESIGN SYSTEM ----------------

#[derive(Clone, Copy)]
struct Palette {
    canvas: egui::Color32,
    panel: egui::Color32,
    surface: egui::Color32,
    surface_inset: egui::Color32,
    surface_hover: egui::Color32,
    surface_selected: egui::Color32,
    input_bg: egui::Color32,
    border: egui::Color32,
    border_strong: egui::Color32,
    text_primary: egui::Color32,
    text_secondary: egui::Color32,
    text_muted: egui::Color32,
    accent: egui::Color32,
    accent_soft: egui::Color32,
    accent_text: egui::Color32,
    brand_ember: egui::Color32,
    success: egui::Color32,
    success_bg: egui::Color32,
    warning: egui::Color32,
    warning_bg: egui::Color32,
    danger: egui::Color32,
    danger_bg: egui::Color32,
    info: egui::Color32,
    info_bg: egui::Color32,
}

impl Palette {
    fn dark() -> Self {
        Self {
            canvas: egui::Color32::from_rgb(13, 18, 30),
            panel: egui::Color32::from_rgb(18, 25, 41),
            surface: egui::Color32::from_rgb(24, 34, 53),
            surface_inset: egui::Color32::from_rgb(18, 26, 42),
            surface_hover: egui::Color32::from_rgb(32, 45, 70),
            surface_selected: egui::Color32::from_rgb(29, 49, 82),
            input_bg: egui::Color32::from_rgb(11, 16, 28),
            border: egui::Color32::from_rgb(41, 55, 80),
            border_strong: egui::Color32::from_rgb(63, 83, 117),
            text_primary: egui::Color32::from_rgb(241, 245, 249),
            text_secondary: egui::Color32::from_rgb(163, 179, 204),
            text_muted: egui::Color32::from_rgb(110, 128, 156),
            accent: egui::Color32::from_rgb(59, 130, 246),
            accent_soft: egui::Color32::from_rgba_unmultiplied(59, 130, 246, 36),
            accent_text: egui::Color32::from_rgb(147, 197, 253),
            brand_ember: egui::Color32::from_rgb(249, 115, 22),
            success: egui::Color32::from_rgb(74, 222, 128),
            success_bg: egui::Color32::from_rgba_unmultiplied(34, 197, 94, 32),
            warning: egui::Color32::from_rgb(251, 191, 36),
            warning_bg: egui::Color32::from_rgba_unmultiplied(245, 158, 11, 32),
            danger: egui::Color32::from_rgb(248, 113, 113),
            danger_bg: egui::Color32::from_rgba_unmultiplied(239, 68, 68, 32),
            info: egui::Color32::from_rgb(56, 189, 248),
            info_bg: egui::Color32::from_rgba_unmultiplied(14, 165, 233, 32),
        }
    }

    fn light() -> Self {
        Self {
            canvas: egui::Color32::from_rgb(244, 246, 250),
            panel: egui::Color32::from_rgb(255, 255, 255),
            surface: egui::Color32::from_rgb(255, 255, 255),
            surface_inset: egui::Color32::from_rgb(248, 250, 252),
            surface_hover: egui::Color32::from_rgb(241, 245, 249),
            surface_selected: egui::Color32::from_rgb(239, 246, 255),
            input_bg: egui::Color32::from_rgb(248, 250, 252),
            border: egui::Color32::from_rgb(226, 232, 240),
            border_strong: egui::Color32::from_rgb(203, 213, 225),
            text_primary: egui::Color32::from_rgb(15, 23, 42),
            text_secondary: egui::Color32::from_rgb(71, 85, 105),
            text_muted: egui::Color32::from_rgb(100, 116, 139),
            accent: egui::Color32::from_rgb(37, 99, 235),
            accent_soft: egui::Color32::from_rgba_unmultiplied(37, 99, 235, 24),
            accent_text: egui::Color32::from_rgb(29, 78, 216),
            brand_ember: egui::Color32::from_rgb(234, 88, 12),
            success: egui::Color32::from_rgb(21, 128, 61),
            success_bg: egui::Color32::from_rgba_unmultiplied(22, 163, 74, 26),
            warning: egui::Color32::from_rgb(180, 83, 9),
            warning_bg: egui::Color32::from_rgba_unmultiplied(217, 119, 6, 26),
            danger: egui::Color32::from_rgb(185, 28, 28),
            danger_bg: egui::Color32::from_rgba_unmultiplied(220, 38, 38, 24),
            info: egui::Color32::from_rgb(3, 105, 161),
            info_bg: egui::Color32::from_rgba_unmultiplied(2, 132, 199, 24),
        }
    }

    fn current(dark_mode: bool) -> Self {
        if dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    let p = Palette::current(dark_mode);
    let mut visuals = if dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.override_text_color = Some(p.text_primary);
    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.surface;
    visuals.faint_bg_color = p.surface_inset;
    visuals.extreme_bg_color = p.input_bg;
    visuals.code_bg_color = p.surface_inset;
    visuals.hyperlink_color = p.accent_text;
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, p.accent);
    visuals.window_rounding = egui::Rounding::same(10.0);
    visuals.window_stroke = egui::Stroke::new(1.0_f32, p.border);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(6.0);

    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);

    visuals.widgets.active.bg_fill = p.surface_selected;
    visuals.widgets.active.weak_bg_fill = p.surface_selected;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.rounding = egui::Rounding::same(6.0);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(20.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(13.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::new(13.0, egui::FontFamily::Monospace),
    );
    ctx.set_style(style);
}

// ---------------- UI COMPONENTS ----------------

fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(16.0))
}

fn inset_frame(p: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.surface_inset)
        .stroke(egui::Stroke::new(1.0_f32, p.border))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(12.0, 9.0))
}

fn badge(ui: &mut egui::Ui, text: &str, fg: egui::Color32, bg: egui::Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(egui::Rounding::same(99.0))
        .inner_margin(egui::Margin::symmetric(8.0, 2.5))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        });
}

fn status_badge(ui: &mut egui::Ui, status: &str, p: &Palette) {
    let lower = status.to_lowercase();
    let (fg, bg) = if lower.contains("active")
        || lower.contains("resolved")
        || lower.contains("closed")
        || lower.contains("online")
    {
        (p.success, p.success_bg)
    } else if lower.contains("progress")
        || lower.contains("pending")
        || lower.contains("repair")
        || lower.contains("maintenance")
        || lower.contains("waiting")
    {
        (p.warning, p.warning_bg)
    } else if lower.contains("open") || lower.contains("new") || lower.contains("assigned") {
        (p.info, p.info_bg)
    } else if lower.contains("retired")
        || lower.contains("offline")
        || lower.contains("error")
        || lower.contains("critical")
    {
        (p.danger, p.danger_bg)
    } else {
        (p.text_secondary, p.surface_inset)
    };
    badge(ui, status, fg, bg);
}

fn source_type_badge(ui: &mut egui::Ui, source_type: &str, p: &Palette) {
    let lower = source_type.to_lowercase();
    let label = source_type.to_uppercase();
    let (fg, bg) = if lower.contains("laptop") || lower.contains("device") {
        (p.info, p.info_bg)
    } else if lower.contains("customer") {
        (p.success, p.success_bg)
    } else if lower.contains("agreement") || lower.contains("pdf") {
        (p.warning, p.warning_bg)
    } else if lower.contains("guide") {
        (p.accent_text, p.accent_soft)
    } else {
        (p.text_secondary, p.surface_inset)
    };
    badge(ui, &label, fg, bg);
}

fn primary_button(ui: &mut egui::Ui, label: &str, p: &Palette) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(p.accent)
        .stroke(egui::Stroke::NONE)
        .rounding(egui::Rounding::same(6.0))
        .min_size(egui::vec2(0.0, 32.0)),
    )
}

fn secondary_button(ui: &mut egui::Ui, label: &str, p: &Palette) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(p.text_primary))
            .fill(p.surface_inset)
            .stroke(egui::Stroke::new(1.0_f32, p.border_strong))
            .rounding(egui::Rounding::same(6.0))
            .min_size(egui::vec2(0.0, 32.0)),
    )
}

fn styled_input(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(width)
            .margin(egui::Margin::symmetric(10.0, 7.0)),
    )
}

fn section_header(ui: &mut egui::Ui, title: &str, count: Option<usize>, p: &Palette) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title)
                .size(15.0)
                .strong()
                .color(p.text_primary),
        );
        if let Some(n) = count {
            badge(ui, &n.to_string(), p.text_secondary, p.surface_inset);
        }
    });
}

fn meta_field(ui: &mut egui::Ui, label: &str, value: &str, monospace: bool, p: &Palette) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(
            egui::RichText::new(label.to_uppercase())
                .size(10.5)
                .strong()
                .color(p.text_muted),
        );
        let rt = if monospace {
            egui::RichText::new(value)
                .monospace()
                .size(13.5)
                .color(p.text_primary)
        } else {
            egui::RichText::new(value)
                .size(13.5)
                .color(p.text_primary)
        };
        ui.label(rt);
    });
}

fn selectable_list_card(
    ui: &mut egui::Ui,
    id: egui::Id,
    selected: bool,
    p: &Palette,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let accent_idx = ui.painter().add(egui::Shape::Noop);

    let inner = egui::Frame::none()
        .inner_margin(egui::Margin {
            left: 14.0,
            right: 12.0,
            top: 10.0,
            bottom: 10.0,
        })
        .show(ui, |ui| {
            ui.set_min_width((ui.available_width() - 2.0).max(0.0));
            add_contents(ui);
        });

    let rect = inner.response.rect;
    let resp = ui.interact(rect, id, egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let (fill, stroke) = if selected {
        (p.surface_selected, egui::Stroke::new(1.0_f32, p.accent))
    } else if resp.hovered() {
        (p.surface_hover, egui::Stroke::new(1.0_f32, p.border_strong))
    } else {
        (p.surface, egui::Stroke::new(1.0_f32, p.border))
    };

    ui.painter().set(
        bg_idx,
        egui::epaint::RectShape::new(rect, egui::Rounding::same(8.0), fill, stroke),
    );

    if selected {
        let bar = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 1.0, rect.top() + 6.0),
            egui::pos2(rect.left() + 4.0, rect.bottom() - 6.0),
        );
        ui.painter().set(
            accent_idx,
            egui::Shape::rect_filled(bar, egui::Rounding::same(2.0), p.accent),
        );
    }

    resp
}

fn empty_state_card(ui: &mut egui::Ui, title: &str, subtitle: &str, p: &Palette) {
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        card_frame(p).show(ui, |ui| {
            ui.set_max_width(460.0);
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(title)
                        .size(16.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(subtitle)
                        .size(13.5)
                        .color(p.text_secondary),
                );
                ui.add_space(8.0);
            });
        });
    });
}

fn render_ticket_card(ui: &mut egui::Ui, t: &TicketRecord, show_device: bool, p: &Palette) {
    card_frame(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(&t.ticket_id)
                    .monospace()
                    .strong()
                    .size(12.5)
                    .color(p.accent_text),
            );
            if show_device {
                let dev = t.device_id.as_deref().unwrap_or("General");
                badge(ui, dev, p.text_secondary, p.surface_inset);
            }
            ui.label(
                egui::RichText::new(format!("· Opened {}", t.date_opened))
                    .size(12.0)
                    .color(p.text_muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                status_badge(ui, &t.status, p);
            });
        });

        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(&t.title)
                .strong()
                .size(14.5)
                .color(p.text_primary),
        );
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(&t.problem_description)
                .size(13.5)
                .color(p.text_secondary),
        );

        if let Some(res) = &t.resolution {
            ui.add_space(6.0);
            inset_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("RESOLUTION")
                        .size(10.5)
                        .strong()
                        .color(p.success),
                );
                ui.label(egui::RichText::new(res).size(13.0).color(p.text_primary));
            });
        }
    });
}

// ---------------- APP STATE ----------------

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Laptops,
    Customers,
    Guides,
    Ask,
}

struct CompanyBrainApp {
    active_tab: Tab,
    dark_mode: bool,
    theme_initialized: bool,
    health_status: String,
    health_online: bool,
    error_msg: Option<String>,

    // Laptop tab
    laptop_query: String,
    laptop_detail: Option<LaptopDetail>,

    // Customer tab
    customer_query: String,
    customers: Vec<CustomerSummary>,
    customer_detail: Option<CustomerDetail>,

    // Guides tab
    guide_query: String,
    guides: Vec<GuideSummary>,
    selected_guide_id: Option<i64>,
    guide_detail: Option<GuideDetail>,
    md_cache: CommonMarkCache,

    // Ask AI tab
    ask_query: String,
    ask_response: Option<AskResponse>,
}

impl CompanyBrainApp {
    fn new() -> Self {
        let mut app = Self {
            active_tab: Tab::Laptops,
            dark_mode: true,
            theme_initialized: false,
            health_status: "Checking API...".to_string(),
            health_online: false,
            error_msg: None,
            laptop_query: String::new(),
            laptop_detail: None,
            customer_query: String::new(),
            customers: Vec::new(),
            customer_detail: None,
            guide_query: String::new(),
            guides: Vec::new(),
            selected_guide_id: None,
            guide_detail: None,
            md_cache: CommonMarkCache::default(),
            ask_query: String::new(),
            ask_response: None,
        };
        app.check_health();
        app.search_customers();
        app.search_guides();
        app
    }

    fn check_health(&mut self) {
        match ureq::get(&format!("{API_BASE}/api/health")).call() {
            Ok(resp) => match resp.into_json::<HealthResponse>() {
                Ok(h) if h.status == "ok" => {
                    self.health_online = true;
                    self.health_status = format!("Online · {}", h.container);
                }
                _ => {
                    self.health_online = false;
                    self.health_status = "API Error".to_string();
                }
            },
            Err(e) => {
                self.health_online = false;
                self.health_status = format!("Offline: {e}");
            }
        }
    }

    fn lookup_laptop(&mut self, device_id: &str) {
        let id = device_id.trim();
        if id.is_empty() {
            return;
        }
        self.error_msg = None;
        let url = format!("{API_BASE}/api/laptops/{id}");
        match ureq::get(&url).call() {
            Ok(resp) => match resp.into_json::<LaptopDetail>() {
                Ok(d) => self.laptop_detail = Some(d),
                Err(e) => self.error_msg = Some(format!("Parse error: {e}")),
            },
            Err(e) => {
                self.laptop_detail = None;
                self.error_msg = Some(format!("Laptop lookup failed: {e}"));
            }
        }
    }

    fn search_customers(&mut self) {
        self.error_msg = None;
        let req = ureq::get(&format!("{API_BASE}/api/customers"));
        let req = if self.customer_query.trim().is_empty() {
            req
        } else {
            req.query("q", self.customer_query.trim())
        };
        match req.call() {
            Ok(resp) => match resp.into_json::<CustomersListResponse>() {
                Ok(data) => self.customers = data.customers,
                Err(e) => self.error_msg = Some(format!("Parse error: {e}")),
            },
            Err(e) => self.error_msg = Some(format!("Customer search failed: {e}")),
        }
    }

    fn load_customer(&mut self, customer_id: &str) {
        self.error_msg = None;
        let url = format!("{API_BASE}/api/customers/{customer_id}");
        match ureq::get(&url).call() {
            Ok(resp) => match resp.into_json::<CustomerDetail>() {
                Ok(c) => self.customer_detail = Some(c),
                Err(e) => self.error_msg = Some(format!("Parse error: {e}")),
            },
            Err(e) => self.error_msg = Some(format!("Failed to load customer: {e}")),
        }
    }

    fn search_guides(&mut self) {
        self.error_msg = None;
        let req = ureq::get(&format!("{API_BASE}/api/guides"));
        let req = if self.guide_query.trim().is_empty() {
            req
        } else {
            req.query("q", self.guide_query.trim())
        };
        match req.call() {
            Ok(resp) => match resp.into_json::<GuidesListResponse>() {
                Ok(data) => self.guides = data.guides,
                Err(e) => self.error_msg = Some(format!("Parse error: {e}")),
            },
            Err(e) => self.error_msg = Some(format!("Guide search failed: {e}")),
        }
    }

    fn load_guide(&mut self, guide_id: i64) {
        self.error_msg = None;
        let url = format!("{API_BASE}/api/guides/{guide_id}");
        match ureq::get(&url).call() {
            Ok(resp) => match resp.into_json::<GuideDetail>() {
                Ok(g) => {
                    self.selected_guide_id = Some(guide_id);
                    self.guide_detail = Some(g);
                }
                Err(e) => self.error_msg = Some(format!("Parse error: {e}")),
            },
            Err(e) => self.error_msg = Some(format!("Failed to load guide: {e}")),
        }
    }

    fn ask_ai(&mut self) {
        let q = self.ask_query.trim();
        if q.is_empty() {
            return;
        }
        self.error_msg = None;
        let url = format!("{API_BASE}/api/ask");
        match ureq::post(&url).send_json(ureq::json!({ "question": q })) {
            Ok(resp) => match resp.into_json::<AskResponse>() {
                Ok(data) => self.ask_response = Some(data),
                Err(e) => self.error_msg = Some(format!("Parse error: {e}")),
            },
            Err(e) => self.error_msg = Some(format!("Ask AI failed: {e}")),
        }
    }
}

// ---------------- UI RENDERING ----------------

impl eframe::App for CompanyBrainApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.theme_initialized {
            apply_theme(ctx, self.dark_mode);
            self.theme_initialized = true;
        }

        let p = Palette::current(self.dark_mode);
        let mut toggle_theme = false;
        let mut refresh_health = false;

        // Top navigation bar
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::none()
                    .fill(p.panel)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::symmetric(18.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Brand emblem + title
                    let (emblem_rect, _) =
                        ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        emblem_rect,
                        egui::Rounding::same(7.0),
                        p.brand_ember,
                    );
                    ui.painter().text(
                        emblem_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "CB",
                        egui::FontId::new(11.5, egui::FontFamily::Proportional),
                        egui::Color32::WHITE,
                    );

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            egui::RichText::new("Company Brain")
                                .size(15.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.label(
                            egui::RichText::new("Ember Island IT Services")
                                .size(11.0)
                                .color(p.text_muted),
                        );
                    });

                    ui.add_space(16.0);

                    // Segmented navigation pills
                    let tabs = [
                        (Tab::Laptops, "Laptop Lookup"),
                        (Tab::Customers, "Customers"),
                        (Tab::Guides, "Support Guides"),
                        (Tab::Ask, "Ask AI"),
                    ];
                    egui::Frame::none()
                        .fill(p.surface_inset)
                        .stroke(egui::Stroke::new(1.0_f32, p.border))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(3.0))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            ui.horizontal(|ui| {
                                for (tab, label) in tabs {
                                    let active = self.active_tab == tab;
                                    let btn = egui::Button::new(
                                        egui::RichText::new(label)
                                            .size(13.0)
                                            .strong()
                                            .color(if active {
                                                p.text_primary
                                            } else {
                                                p.text_secondary
                                            }),
                                    )
                                    .fill(if active {
                                        p.surface_selected
                                    } else {
                                        egui::Color32::TRANSPARENT
                                    })
                                    .stroke(if active {
                                        egui::Stroke::new(1.0_f32, p.accent)
                                    } else {
                                        egui::Stroke::NONE
                                    })
                                    .rounding(egui::Rounding::same(6.0))
                                    .min_size(egui::vec2(0.0, 28.0));

                                    if ui.add(btn).clicked() {
                                        self.active_tab = tab;
                                    }
                                }
                            });
                        });

                    // Right side controls: theme toggle + health badge
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_label = if self.dark_mode { "Light" } else { "Dark" };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(theme_label)
                                        .size(12.5)
                                        .color(p.text_secondary),
                                )
                                .fill(p.surface_inset)
                                .stroke(egui::Stroke::new(1.0_f32, p.border))
                                .rounding(egui::Rounding::same(6.0))
                                .min_size(egui::vec2(0.0, 28.0)),
                            )
                            .on_hover_text("Switch color theme")
                            .clicked()
                        {
                            toggle_theme = true;
                        }

                        // Clickable API health pill
                        let (dot_color, pill_bg, text_color) = if self.health_online {
                            (p.success, p.success_bg, p.success)
                        } else {
                            (p.danger, p.danger_bg, p.danger)
                        };
                        let health_resp = egui::Frame::none()
                            .fill(pill_bg)
                            .rounding(egui::Rounding::same(99.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let (dot_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(8.0, 8.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(
                                        dot_rect.center(),
                                        3.8,
                                        dot_color,
                                    );
                                    ui.label(
                                        egui::RichText::new(&self.health_status)
                                            .size(12.0)
                                            .strong()
                                            .color(text_color),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_text("Click to re-check API health");
                        if health_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if health_resp.clicked() {
                            refresh_health = true;
                        }
                    });
                });
            });

        if toggle_theme {
            self.dark_mode = !self.dark_mode;
            apply_theme(ctx, self.dark_mode);
        }
        if refresh_health {
            self.check_health();
        }

        let p = Palette::current(self.dark_mode);

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::same(18.0)),
            )
            .show(ctx, |ui| {
                // Dismissible error alert banner
                let mut dismiss_error = false;
                if let Some(err) = &self.error_msg {
                    egui::Frame::none()
                        .fill(p.danger_bg)
                        .stroke(egui::Stroke::new(1.0_f32, p.danger))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Error")
                                        .strong()
                                        .color(p.danger),
                                );
                                ui.label(egui::RichText::new(err).color(p.text_primary));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    egui::RichText::new("Dismiss")
                                                        .size(12.0)
                                                        .color(p.danger),
                                                )
                                                .fill(egui::Color32::TRANSPARENT)
                                                .stroke(egui::Stroke::new(1.0_f32, p.danger))
                                                .rounding(egui::Rounding::same(5.0)),
                                            )
                                            .clicked()
                                        {
                                            dismiss_error = true;
                                        }
                                    },
                                );
                            });
                        });
                    ui.add_space(12.0);
                }
                if dismiss_error {
                    self.error_msg = None;
                }

                match self.active_tab {
                    Tab::Laptops => self.ui_laptops(ui, &p),
                    Tab::Customers => self.ui_customers(ui, &p),
                    Tab::Guides => self.ui_guides(ui, &p),
                    Tab::Ask => self.ui_ask(ui, &p),
                }
            });
    }
}

impl CompanyBrainApp {
    fn ui_laptops(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let mut trigger_lookup = false;

        // Search bar card
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Device Lookup")
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                let input_w = (ui.available_width() - 130.0).max(200.0);
                let resp = styled_input(
                    ui,
                    &mut self.laptop_query,
                    "Enter Device ID (e.g. LAP-1001)...",
                    input_w,
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    trigger_lookup = true;
                }
                if primary_button(ui, "Find Laptop", p).clicked() {
                    trigger_lookup = true;
                }
            });
        });

        if trigger_lookup {
            let q = self.laptop_query.clone();
            self.lookup_laptop(&q);
        }

        ui.add_space(14.0);

        let mut jump_to_customer: Option<String> = None;

        if let Some(d) = &self.laptop_detail {
            egui::ScrollArea::vertical()
                .id_salt("laptop_detail_scroll")
                .show(ui, |ui| {
                    // Laptop summary header card
                    card_frame(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            badge(ui, &d.device_id, p.accent_text, p.accent_soft);
                            ui.label(
                                egui::RichText::new(format!("{} {}", d.manufacturer, d.model))
                                    .size(20.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    status_badge(ui, &d.status, p);
                                },
                            );
                        });

                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(10.0);

                        // Metadata grid
                        egui::Grid::new("laptop_meta_grid")
                            .num_columns(4)
                            .spacing(egui::vec2(28.0, 14.0))
                            .show(ui, |ui| {
                                meta_field(ui, "Serial Number", &d.serial_number, true, p);
                                meta_field(ui, "Operating System", &d.os, false, p);
                                meta_field(ui, "Site", &d.site, false, p);
                                meta_field(ui, "Support Contact", &d.support_email, false, p);
                                ui.end_row();
                            });

                        ui.add_space(12.0);
                        inset_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Assigned Customer")
                                        .size(12.5)
                                        .color(p.text_muted),
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} ({})",
                                        d.org_name, d.customer_id
                                    ))
                                    .strong()
                                    .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if secondary_button(ui, "Open Customer Record →", p)
                                            .clicked()
                                        {
                                            jump_to_customer = Some(d.customer_id.clone());
                                        }
                                    },
                                );
                            });
                        });
                    });

                    ui.add_space(16.0);
                    section_header(ui, "Linked Support Tickets", Some(d.tickets.len()), p);
                    ui.add_space(8.0);

                    if d.tickets.is_empty() {
                        inset_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                egui::RichText::new("No support tickets linked to this laptop.")
                                    .color(p.text_secondary),
                            );
                        });
                    } else {
                        for t in &d.tickets {
                            render_ticket_card(ui, t, false, p);
                            ui.add_space(8.0);
                        }
                    }
                });
        } else {
            empty_state_card(
                ui,
                "Look Up a Company Laptop",
                "Enter a device ID above to inspect hardware specs, site assignment, customer details, and linked support tickets.",
                p,
            );
        }

        if let Some(cid) = jump_to_customer {
            self.active_tab = Tab::Customers;
            self.load_customer(&cid);
        }
    }

    fn ui_customers(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let mut trigger_search = false;
        let mut selected_customer: Option<String> = None;
        let mut jump_to_laptop: Option<String> = None;

        let active_customer_id = self
            .customer_detail
            .as_ref()
            .map(|c| c.customer_id.clone());

        egui::SidePanel::left("customers_sidebar")
            .resizable(true)
            .default_width(320.0)
            .min_width(250.0)
            .max_width(460.0)
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin {
                        left: 0.0,
                        right: 14.0,
                        top: 0.0,
                        bottom: 0.0,
                    }),
            )
            .show_inside(ui, |ui| {
                // Search controls
                card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let resp = styled_input(
                        ui,
                        &mut self.customer_query,
                        "Filter by name, ID, or site...",
                        ui.available_width(),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        trigger_search = true;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, "Search", p).clicked() {
                            trigger_search = true;
                        }
                        if secondary_button(ui, "Show All", p).clicked() {
                            self.customer_query.clear();
                            trigger_search = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{} found", self.customers.len()))
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                        });
                    });
                });

                ui.add_space(10.0);

                // Customer list
                egui::ScrollArea::vertical()
                    .id_salt("cust_list")
                    .show(ui, |ui| {
                        for c in &self.customers {
                            let is_selected = active_customer_id
                                .as_deref()
                                .is_some_and(|id| id == c.customer_id);
                            let resp = selectable_list_card(
                                ui,
                                ui.make_persistent_id(("cust_row", &c.customer_id)),
                                is_selected,
                                p,
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.label(
                                        egui::RichText::new(&c.org_name)
                                            .strong()
                                            .size(14.0)
                                            .color(p.text_primary),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(&c.customer_id)
                                                .monospace()
                                                .size(11.5)
                                                .color(p.accent_text),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!("· {}", c.site))
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        );
                                    });
                                    ui.label(
                                        egui::RichText::new(&c.support_email)
                                            .size(11.5)
                                            .color(p.text_muted),
                                    );
                                },
                            );
                            if resp.clicked() {
                                selected_customer = Some(c.customer_id.clone());
                            }
                            ui.add_space(6.0);
                        }
                    });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(p.canvas))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("cust_detail")
                    .show(ui, |ui| {
                        if let Some(c) = &self.customer_detail {
                            // Customer profile header card
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&c.org_name)
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    badge(ui, &c.customer_id, p.accent_text, p.accent_soft);
                                });
                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    meta_field(ui, "Site", &c.site, false, p);
                                    ui.add_space(24.0);
                                    meta_field(ui, "Support Email", &c.support_email, false, p);
                                    ui.add_space(24.0);
                                    meta_field(
                                        ui,
                                        "Summary",
                                        &format!(
                                            "{} agreements · {} laptops · {} tickets",
                                            c.agreements.len(),
                                            c.laptops.len(),
                                            c.tickets.len()
                                        ),
                                        false,
                                        p,
                                    );
                                });
                            });

                            // Support Agreements
                            ui.add_space(16.0);
                            section_header(
                                ui,
                                "Support Agreements",
                                Some(c.agreements.len()),
                                p,
                            );
                            ui.add_space(8.0);

                            if c.agreements.is_empty() {
                                inset_frame(p).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new("No support agreements on file.")
                                            .color(p.text_secondary),
                                    );
                                });
                            } else {
                                for a in &c.agreements {
                                    card_frame(p).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(&a.title)
                                                            .strong()
                                                            .size(14.5)
                                                            .color(p.text_primary),
                                                    );
                                                    badge(
                                                        ui,
                                                        &a.agreement_id,
                                                        p.warning,
                                                        p.warning_bg,
                                                    );
                                                });
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "Valid {} to {}",
                                                        a.valid_from, a.valid_to
                                                    ))
                                                    .size(12.5)
                                                    .color(p.text_secondary),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if secondary_button(ui, "Open PDF ↗", p)
                                                        .clicked()
                                                    {
                                                        let _ = open::that(format!(
                                                            "{API_BASE}{}",
                                                            a.pdf_url
                                                        ));
                                                    }
                                                },
                                            );
                                        });
                                    });
                                    ui.add_space(8.0);
                                }
                            }

                            // Laptops
                            ui.add_space(10.0);
                            section_header(ui, "Assigned Laptops", Some(c.laptops.len()), p);
                            ui.add_space(8.0);

                            if c.laptops.is_empty() {
                                inset_frame(p).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new("No laptops assigned.")
                                            .color(p.text_secondary),
                                    );
                                });
                            } else {
                                card_frame(p).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    for (idx, l) in c.laptops.iter().enumerate() {
                                        if idx > 0 {
                                            ui.separator();
                                        }
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new(&l.device_id)
                                                            .monospace()
                                                            .strong()
                                                            .size(12.5)
                                                            .color(p.accent_text),
                                                    )
                                                    .fill(p.accent_soft)
                                                    .stroke(egui::Stroke::NONE)
                                                    .rounding(egui::Rounding::same(6.0)),
                                                )
                                                .on_hover_text("Open laptop record")
                                                .clicked()
                                            {
                                                jump_to_laptop = Some(l.device_id.clone());
                                            }
                                            ui.vertical(|ui| {
                                                ui.spacing_mut().item_spacing.y = 1.0;
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} {}",
                                                        l.manufacturer, l.model
                                                    ))
                                                    .strong()
                                                    .color(p.text_primary),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "S/N {} · {} · {}",
                                                        l.serial_number, l.os, l.site
                                                    ))
                                                    .size(12.0)
                                                    .color(p.text_muted),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    status_badge(ui, &l.status, p);
                                                },
                                            );
                                        });
                                    }
                                });
                            }

                            // Support Tickets
                            ui.add_space(16.0);
                            section_header(ui, "Support Tickets", Some(c.tickets.len()), p);
                            ui.add_space(8.0);

                            if c.tickets.is_empty() {
                                inset_frame(p).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new("No support tickets for this customer.")
                                            .color(p.text_secondary),
                                    );
                                });
                            } else {
                                for t in &c.tickets {
                                    render_ticket_card(ui, t, true, p);
                                    ui.add_space(8.0);
                                }
                            }
                        } else {
                            empty_state_card(
                                ui,
                                "Select a Customer",
                                "Choose a customer from the directory on the left to view their agreements, assigned laptops, and ticket history.",
                                p,
                            );
                        }
                    });
            });

        if trigger_search {
            self.search_customers();
        }
        if let Some(cid) = selected_customer {
            self.load_customer(&cid);
        }
        if let Some(did) = jump_to_laptop {
            self.active_tab = Tab::Laptops;
            self.laptop_query = did.clone();
            self.lookup_laptop(&did);
        }
    }

    fn ui_guides(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let mut trigger_search = false;
        let mut selected_guide: Option<i64> = None;

        egui::SidePanel::left("guides_sidebar")
            .resizable(true)
            .default_width(320.0)
            .min_width(250.0)
            .max_width(460.0)
            .frame(
                egui::Frame::none()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin {
                        left: 0.0,
                        right: 14.0,
                        top: 0.0,
                        bottom: 0.0,
                    }),
            )
            .show_inside(ui, |ui| {
                card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let resp = styled_input(
                        ui,
                        &mut self.guide_query,
                        "Search guides by keyword...",
                        ui.available_width(),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        trigger_search = true;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, "Search", p).clicked() {
                            trigger_search = true;
                        }
                        if secondary_button(ui, "Show All", p).clicked() {
                            self.guide_query.clear();
                            trigger_search = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{} guides", self.guides.len()))
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                        });
                    });
                });

                ui.add_space(10.0);

                egui::ScrollArea::vertical()
                    .id_salt("guide_list")
                    .show(ui, |ui| {
                        for g in &self.guides {
                            let is_selected = self.selected_guide_id == Some(g.guide_id);
                            let resp = selectable_list_card(
                                ui,
                                ui.make_persistent_id(("guide_row", g.guide_id)),
                                is_selected,
                                p,
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 5.0;
                                    ui.label(
                                        egui::RichText::new(&g.title)
                                            .strong()
                                            .size(13.5)
                                            .color(p.text_primary),
                                    );
                                    badge(
                                        ui,
                                        &format!("v{}", g.version),
                                        p.accent_text,
                                        p.accent_soft,
                                    );
                                },
                            );
                            if resp.clicked() {
                                selected_guide = Some(g.guide_id);
                            }
                            ui.add_space(6.0);
                        }
                    });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(p.canvas))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("guide_detail")
                    .show(ui, |ui| {
                        if let Some(g) = &self.guide_detail {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&g.title)
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    badge(
                                        ui,
                                        &format!("Version {}", g.version),
                                        p.accent_text,
                                        p.accent_soft,
                                    );
                                });
                                ui.add_space(10.0);
                                ui.separator();
                                ui.add_space(10.0);
                                CommonMarkViewer::new().show(ui, &mut self.md_cache, &g.content_md);
                            });
                        } else {
                            empty_state_card(
                                ui,
                                "Select a Support Guide",
                                "Pick a guide from the library on the left to read procedures, troubleshooting steps, and documentation.",
                                p,
                            );
                        }
                    });
            });

        if trigger_search {
            self.search_guides();
        }
        if let Some(gid) = selected_guide {
            self.load_guide(gid);
        }
    }

    fn ui_ask(&mut self, ui: &mut egui::Ui, p: &Palette) {
        let mut trigger = false;

        // Prompt bar card
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Ask AI")
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                let input_w = (ui.available_width() - 95.0).max(200.0);
                let resp = styled_input(
                    ui,
                    &mut self.ask_query,
                    "Ask about laptops, customer agreements, SLAs, or support procedures...",
                    input_w,
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    trigger = true;
                }
                if primary_button(ui, "Ask", p).clicked() {
                    trigger = true;
                }
            });
        });

        ui.add_space(14.0);

        let mut nav_target: Option<String> = None;

        if let Some(resp) = &self.ask_response {
            egui::ScrollArea::vertical()
                .id_salt("ask_scroll")
                .show(ui, |ui| {
                    // Answer card
                    card_frame(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            badge(ui, "AI ANSWER", p.accent_text, p.accent_soft);
                            ui.label(
                                egui::RichText::new("Synthesized from company knowledge base")
                                    .size(12.0)
                                    .color(p.text_muted),
                            );
                        });
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(8.0);
                        CommonMarkViewer::new().show(ui, &mut self.md_cache, &resp.answer);
                    });

                    ui.add_space(16.0);
                    section_header(ui, "Retrieved Sources", Some(resp.sources.len()), p);
                    ui.add_space(8.0);

                    if resp.sources.is_empty() {
                        inset_frame(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                egui::RichText::new("No external sources cited.")
                                    .color(p.text_secondary),
                            );
                        });
                    } else {
                        for s in &resp.sources {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    source_type_badge(ui, &s.source_type, p);
                                    ui.label(
                                        egui::RichText::new(&s.label)
                                            .size(14.0)
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if let Some(url) = &s.url {
                                                if url.starts_with("/api/") {
                                                    if secondary_button(ui, "Open PDF ↗", p)
                                                        .clicked()
                                                    {
                                                        let _ =
                                                            open::that(format!("{API_BASE}{url}"));
                                                    }
                                                } else if url.starts_with("/#") {
                                                    if secondary_button(ui, "Open →", p).clicked()
                                                    {
                                                        nav_target = Some(url.clone());
                                                    }
                                                }
                                            }
                                        },
                                    );
                                });
                            });
                            ui.add_space(8.0);
                        }
                    }
                });
        } else {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                card_frame(p).show(ui, |ui| {
                    ui.set_max_width(580.0);
                    ui.vertical_centered(|ui| {
                        ui.add_space(6.0);
                        badge(ui, "KNOWLEDGE ASSISTANT", p.accent_text, p.accent_soft);
                        ui.add_space(10.0);
                        ui.label(
                            egui::RichText::new("Ask Company Brain")
                                .size(19.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(
                                "Ask a question about a laptop, customer agreement, ticket history, or support procedure. Sources will link directly to records and PDFs.",
                            )
                            .size(13.5)
                            .color(p.text_secondary),
                        );
                        ui.add_space(14.0);
                        ui.label(
                            egui::RichText::new("TRY AN EXAMPLE")
                                .size(11.0)
                                .strong()
                                .color(p.text_muted),
                        );
                        ui.add_space(6.0);
                        let examples = [
                            "Which laptops have open support tickets?",
                            "What support agreements are currently active?",
                            "How do we handle a laptop hardware replacement?",
                        ];
                        for ex in examples {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(ex)
                                            .size(13.0)
                                            .color(p.text_primary),
                                    )
                                    .fill(p.surface_inset)
                                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                                    .rounding(egui::Rounding::same(8.0))
                                    .min_size(egui::vec2(380.0, 32.0)),
                                )
                                .clicked()
                            {
                                self.ask_query = ex.to_string();
                                trigger = true;
                            }
                            ui.add_space(4.0);
                        }
                        ui.add_space(4.0);
                    });
                });
            });
        }

        if trigger {
            self.ask_ai();
        }

        if let Some(target) = nav_target {
            if let Some(id) = target.strip_prefix("/#laptop/") {
                self.active_tab = Tab::Laptops;
                self.laptop_query = id.to_string();
                self.lookup_laptop(id);
            } else if let Some(id) = target.strip_prefix("/#customer/") {
                self.active_tab = Tab::Customers;
                self.load_customer(id);
            } else if let Some(id) = target
                .strip_prefix("/#guide/")
                .and_then(|s| s.parse::<i64>().ok())
            {
                self.active_tab = Tab::Guides;
                self.load_guide(id);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Company Brain — Ember Island IT Services",
        options,
        Box::new(|_cc| Ok(Box::new(CompanyBrainApp::new()))),
    )
}
