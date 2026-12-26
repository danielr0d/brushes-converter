use eframe::egui;

const fn rgb(hex: u32) -> egui::Color32 {
    egui::Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const COLOR_BG: egui::Color32 = rgb(0x93CEF2);
pub const COLOR_BG_BOTTOM: egui::Color32 = rgb(0xD6F0FF);
pub const COLOR_HEADER: egui::Color32 = rgb(0xD3ECF8);
pub const COLOR_BAR: egui::Color32 = rgb(0xF4A259);
pub const COLOR_BAR_TOP: egui::Color32 = rgb(0xFBC389);
pub const COLOR_ON_BAR: egui::Color32 = rgb(0x4A2A0E);
pub const COLOR_SURFACE: egui::Color32 = rgb(0xFFF8EC);
pub const COLOR_SURFACE_BORDER: egui::Color32 = rgb(0xD9C29A);
/// Recessed areas inside a cream surface.
pub const COLOR_WELL: egui::Color32 = rgb(0xF3E9D6);
pub const COLOR_INK: egui::Color32 = rgb(0x4B3F36);
pub const COLOR_MUTED_TEXT: egui::Color32 = rgb(0x6E5F51);
pub const COLOR_TITLE: egui::Color32 = rgb(0x2F5D7C);
pub const COLOR_ACCENT: egui::Color32 = rgb(0x5AA6D6);
pub const COLOR_ON_BLUE: egui::Color32 = rgb(0x0F2B40);
pub const COLOR_ON_PINK: egui::Color32 = rgb(0x4B2330);
pub const COLOR_ON_DISABLED: egui::Color32 = rgb(0x5A4C3F);
pub const COLOR_ERROR_BG: egui::Color32 = rgb(0xFDE6E6);
pub const COLOR_ERROR_TEXT: egui::Color32 = rgb(0x7A2C36);
pub const COLOR_WARNING_BG: egui::Color32 = rgb(0xFBEFC4);
pub const COLOR_WARNING_TEXT: egui::Color32 = rgb(0x6E5512);
pub const COLOR_SUCCESS_BG: egui::Color32 = rgb(0xE4F4D8);
pub const COLOR_SUCCESS_TEXT: egui::Color32 = rgb(0x2E5520);
pub const COLOR_PETAL: egui::Color32 = rgb(0xF7A8BC);
pub const COLOR_POLLEN: egui::Color32 = rgb(0xF7C948);
pub const COLOR_CLOUD_LIP: egui::Color32 = rgb(0xA7D2EA);
/// Translucent white that blends evenly; `Color32::from_white_alpha`
/// converts through linear space and comes out nearly opaque.
pub const fn white(alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha)
}

/// Translucent blue used under raised surfaces.
pub const SHADOW: egui::Color32 = egui::Color32::from_rgba_premultiplied(8, 17, 22, 46);

/// Chip fills and text colors, as (fill, text).
pub const CHIP_PINK: (egui::Color32, egui::Color32) = (rgb(0xFCDDE5), rgb(0x8A3A4E));
pub const CHIP_BLUE: (egui::Color32, egui::Color32) = (rgb(0xD6EAF8), rgb(0x2A5675));
pub const CHIP_PURPLE: (egui::Color32, egui::Color32) = (rgb(0xE6DDF6), rgb(0x563F86));
pub const CHIP_YELLOW: (egui::Color32, egui::Color32) = (rgb(0xFBEFC4), rgb(0x6E5512));

/// Heavier weight of the body font, for buttons, chips and values.
pub fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("bold".into()))
}

/// Rounded display font, for the title and headings.
pub fn display(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("display".into()))
}

/// Registers the bundled fonts, keeping egui's own as fallback for glyphs
/// they lack (such as "➡").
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
