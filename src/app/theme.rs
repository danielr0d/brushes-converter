use eframe::egui;

pub const COLOR_BG: egui::Color32 = egui::Color32::from_rgb(0xA9, 0xD8, 0xF0);
pub const COLOR_SURFACE: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xF8, 0xEC);
pub const COLOR_SURFACE_BORDER: egui::Color32 = egui::Color32::from_rgb(0xE2, 0xCF, 0xAE);
pub const COLOR_ACCENT: egui::Color32 = egui::Color32::from_rgb(0x5A, 0xA6, 0xD6);
pub const COLOR_MUTED_TEXT: egui::Color32 = egui::Color32::from_rgb(0x6E, 0x5F, 0x51);
pub const COLOR_INK: egui::Color32 = egui::Color32::from_rgb(0x4B, 0x3F, 0x36);
pub const COLOR_ERROR_TEXT: egui::Color32 = egui::Color32::from_rgb(0x7A, 0x2C, 0x36);
pub const COLOR_ERROR_BG: egui::Color32 = egui::Color32::from_rgb(0xFD, 0xE6, 0xE6);

/// Heavier weight of the body font, for buttons, chips and values.
pub fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bold".into()))
}

/// Rounded display font, for the title and headings.
pub fn display(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("display".into()))
}

/// Registers the bundled fonts, keeping egui's own as fallback for glyphs
/// they lack (such as "→").
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let fallback = fonts.families[&egui::FontFamily::Proportional].clone();
    let bundled: [(&str, &'static [u8], egui::FontFamily); 3] = [
        (
            "nunito",
            include_bytes!("../../assets/fonts/Nunito-SemiBold.ttf"),
            egui::FontFamily::Proportional,
        ),
        (
            "nunito-bold",
            include_bytes!("../../assets/fonts/Nunito-ExtraBold.ttf"),
            egui::FontFamily::Name("bold".into()),
        ),
        (
            "fredoka",
            include_bytes!("../../assets/fonts/Fredoka-SemiBold.ttf"),
            egui::FontFamily::Name("display".into()),
        ),
    ];
    for (name, bytes, family) in bundled {
        fonts
            .font_data
            .insert(name.to_owned(), egui::FontData::from_static(bytes));
        let mut chain = vec![name.to_owned()];
        chain.extend(fallback.iter().cloned());
        fonts.families.insert(family, chain);
    }
    ctx.set_fonts(fonts);
}

/// Applies the app's pastel theme, spacing, and typography. Call once at startup.
pub fn apply_style(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut style = (*ctx.style()).clone();

    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = COLOR_BG;
    visuals.window_fill = COLOR_BG;
    visuals.extreme_bg_color = COLOR_SURFACE;
    visuals.faint_bg_color = COLOR_SURFACE;
    visuals.selection.bg_fill = COLOR_ACCENT;
    visuals.override_text_color = Some(COLOR_INK);
    visuals.error_fg_color = COLOR_ERROR_TEXT;
    visuals.hyperlink_color = COLOR_ACCENT;
    visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
    visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
    visuals.widgets.active.rounding = egui::Rounding::same(6.0);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(6.0);
    visuals.window_rounding = egui::Rounding::same(8.0);
    style.visuals = visuals;

    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);

    style.text_styles.insert(
        egui::TextStyle::Heading,
        display(23.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.5, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        bold(14.0),
    );

    ctx.set_style(style);
}
