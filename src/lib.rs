pub mod astro;
pub mod cities;
pub mod config;
pub mod export;
pub mod i18n;
pub mod jkp;
pub mod pdf;
pub mod photo;
pub mod ui;
pub mod vedic;

pub fn load_window_icon() -> eframe::egui::IconData {
    const RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");
    eframe::egui::IconData {
        rgba: RGBA.to_vec(),
        width: 64,
        height: 64,
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Astro Explorer",
        options,
        Box::new(|cc| Ok(Box::new(ui::app::AstroExplorerApp::new(cc)))),
    );
}
