use rgb_separation::app::App;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RGB-Separation")
            .with_inner_size([1400.0, 900.0]),
        ..Default::default()
    };

    eframe::run_native(
        "rgb_separation",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
