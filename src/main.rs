#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Flex TFT · Bàn tập xoay bài")
            .with_inner_size([1540.0, 960.0])
            .with_min_inner_size([1180.0, 740.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Flex TFT",
        options,
        Box::new(|cc| Ok(Box::new(flex_tft::ui::FlexApp::new(cc)))),
    )
}
