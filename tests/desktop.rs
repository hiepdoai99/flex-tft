#![cfg(feature = "desktop")]

#[test]
fn bundled_fonts_can_render_vietnamese_ui() {
    use eframe::egui::{Context, FontId, RawInput};
    let ctx = Context::default();
    flex_tft::desktop::configure_fonts(&ctx);
    let _ = ctx.run(RawInput::default(), |ctx| {
        ctx.fonts(|fonts| {
            assert!(fonts.has_glyphs(
                &FontId::proportional(16.0),
                "Đội hình tướng cửa hàng chuỗi thắng thua mảnh đồ lõi nâng cấp giữ máu"
            ));
        });
    });
}
