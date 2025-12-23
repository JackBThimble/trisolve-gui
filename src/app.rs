use eframe::{App, Frame, egui};

#[derive(Default)]
pub struct TriangleApp {
    a: String,
    b: String,
    c: String,
    A: String,
    B: String,
    C: String,
    solutions: Vec<trisolve::TriangleSolution>,
    error: Option<String>,
    show_trace: bool,
}

fn parse_opt(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        t.parse::<f64>().ok()
    }
}

impl App for TriangleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Triangle Solver");
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Sides");
                ui.separator();
                ui.label("a:");
                ui.text_edit_singleline(&mut self.a);
                ui.label("b:");
                ui.text_edit_singleline(&mut self.b);
                ui.label("c:");
                ui.text_edit_singleline(&mut self.c);
            });

            ui.horizontal(|ui| {
                ui.label("Angles");
                ui.separator();
                ui.label("A:");
                ui.text_edit_singleline(&mut self.A);
                ui.label("B:");
                ui.text_edit_singleline(&mut self.B);
                ui.label("C:");
                ui.text_edit_singleline(&mut self.C);
            });

            ui.checkbox(&mut self.show_trace, "Show derivation trace");

            if ui.button("Solve").clicked() {
                self.solve();
            }

            ui.separator();

            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::RED, err);
            }

            for (i, sol) in self.solutions.iter().enumerate() {
                ui.group(|ui| {
                    ui.label(format!("Solution #{}", i + 1));
                    ui.monospace(format!(
                        "a = {:.6}\nb = {:.6}\nc = {:.6}\nA = {:.6}\nB = {:.6}\nC = {:.6}",
                        sol.a,
                        sol.b,
                        sol.c,
                        sol.A.to_degrees(),
                        sol.B.to_degrees(),
                        sol.C.to_degrees()
                    ));

                    if self.show_trace {
                        ui.separator();
                        ui.label("Derivation:");
                        for step in &sol.trace.steps {
                            ui.monospace(format!("{:?}", step));
                        }
                    }
                });
            }
        });
    }
}

impl TriangleApp {
    fn solve(&mut self) {
        self.error = None;
        self.solutions.clear();

        let mut input = trisolve::TriangleInput::new();

        if let Some(v) = parse_opt(&self.a) {
            input = input.side_a(v);
        }
        if let Some(v) = parse_opt(&self.b) {
            input = input.side_b(v);
        }
        if let Some(v) = parse_opt(&self.c) {
            input = input.side_c(v);
        }
        if let Some(v) = parse_opt(&self.A) {
            input = input.angle_a(v.to_radians());
        }
        if let Some(v) = parse_opt(&self.B) {
            input = input.angle_b(v.to_radians());
        }
        if let Some(v) = parse_opt(&self.C) {
            input = input.angle_c(v.to_radians());
        }

        match trisolve::solve(input) {
            Ok(sols) => self.solutions = sols,
            Err(e) => self.error = Some(format!("{:?}", e)),
        }
    }
}
