use eframe::egui;

pub const COLOR_BG: egui::Color32 = egui::Color32::from_rgb(0x17, 0x18, 0x1C);
pub const COLOR_SURFACE: egui::Color32 = egui::Color32::from_rgb(0x21, 0x23, 0x28);
pub const COLOR_SURFACE_BORDER: egui::Color32 = egui::Color32::from_rgb(0x33, 0x36, 0x3D);
pub const COLOR_ACCENT: egui::Color32 = egui::Color32::from_rgb(0x5B, 0x8D, 0xEF);
pub const COLOR_MUTED_TEXT: egui::Color32 = egui::Color32::from_rgb(0x9A, 0x9E, 0xA6);
pub const COLOR_ERROR_BG: egui::Color32 = egui::Color32::from_rgb(0x3A, 0x1E, 0x1E);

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

/// Applies the app's dark theme, spacing, and typography. Call once at startup.
pub fn apply_style(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut style = (*ctx.style()).clone();

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = COLOR_BG;
    visuals.window_fill = COLOR_BG;
    visuals.extreme_bg_color = COLOR_SURFACE;
    visuals.faint_bg_color = COLOR_SURFACE;
    visuals.selection.bg_fill = COLOR_ACCENT;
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
