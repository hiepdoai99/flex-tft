/// Embed a font with full Vietnamese coverage instead of relying on system
/// fonts, which differ between Windows machines.
pub fn configure_fonts(ctx: &eframe::egui::Context) {
    use eframe::egui::{FontData, FontDefinitions, FontFamily};
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "vietnamese".into(),
        FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")).into(),
    );
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "vietnamese".into());
    ctx.set_fonts(fonts);
}
