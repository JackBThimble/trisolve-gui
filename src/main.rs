mod app;
use app::TriangleApp;
use eframe::{App, Frame, egui};
use trisolve::{TriangleInput, solve};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Triangle Solver",
        options,
        Box::new(|_cc| Ok(Box::new(TriangleApp::default()))),
    )
}
