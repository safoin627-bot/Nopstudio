mod cloud;
mod dom;
mod runtime;
mod sync;

use dom::PlaceDoc;
use eframe::egui;
use runtime::{PlayState, SimulationRuntime};
use std::collections::HashMap;

struct StudioApp {
    doc: PlaceDoc,
    runtime: SimulationRuntime,
    active_tool: &'static str,
    selected_ref: Option<rbx_dom_weak::Ref>,
    script_tabs: HashMap<String, String>,
    open_tab: String,
    project_sync_status: String,
}

impl Default for StudioApp {
    fn default() -> Self {
        let mut script_tabs = HashMap::new();
        script_tabs.insert(
            "ServerScriptService/Main.server.luau".into(),
            "-- Starter Luau script\nprint(\"Hello from Nopsistudio\")\n".into(),
        );
        Self {
            doc: PlaceDoc::new_empty(),
            runtime: SimulationRuntime::default(),
            active_tool: "Select",
            selected_ref: None,
            script_tabs,
            open_tab: "ServerScriptService/Main.server.luau".into(),
            project_sync_status: "Disconnected (Rojo/Argon)".into(),
        }
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.unstable_dt).min(0.05);
        self.runtime.step(dt);

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for tool in ["Select", "Move", "Scale", "Rotate", "Terrain"] {
                    if ui.selectable_label(self.active_tool == tool, tool).clicked() {
                        self.active_tool = tool;
                    }
                }
                ui.separator();
                if ui.button("Play").clicked() {
                    self.runtime.state = PlayState::Play;
                    self.runtime.output_log.push("[Play] Simulation started".into());
                }
                if ui.button("Stop").clicked() {
                    self.runtime.state = PlayState::Edit;
                    self.runtime.output_log.push("[Play] Simulation stopped".into());
                }
                ui.separator();
                ui.label(&self.project_sync_status);
            });
        });

        egui::SidePanel::left("explorer").resizable(true).default_width(220.0).show(ctx, |ui| {
            ui.heading("Explorer");
            let root_ref = self.doc.dom.root_ref();
            self.draw_tree(ui, root_ref);
        });

        egui::SidePanel::right("properties").resizable(true).default_width(250.0).show(ctx, |ui| {
            ui.heading("Properties");
            if let Some(r) = self.selected_ref {
                if let Some(inst) = self.doc.dom.get_by_ref(r) {
                    ui.label(format!("Class: {}", inst.class));
                    ui.label(format!("Name: {}", inst.name));
                }
            } else {
                ui.label("Select an instance in Explorer.");
            }
        });

        egui::TopBottomPanel::bottom("bottom_dock").resizable(true).default_height(180.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_label(true, "Output");
                if ui.button("Clear").clicked() {
                    self.runtime.output_log.clear();
                }
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                for line in &self.runtime.output_log {
                    ui.label(line);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.open_tab, "__viewport__".into(), "3D Viewport");
                let names: Vec<String> = self.script_tabs.keys().cloned().collect();
                for name in names {
                    ui.selectable_value(&mut self.open_tab, name.clone(), &name);
                }
            });
            ui.separator();

            if self.open_tab == "__viewport__" {
                ui.label(format!("Tool: {} | State: {:?}", self.active_tool, self.runtime.state));
                ui.label("Hook wgpu swapchain/render texture + gizmo raycasting here.");
            } else if let Some(buf) = self.script_tabs.get_mut(&self.open_tab) {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(buf)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY),
                    );
                });
            }
        });

        if self.runtime.state == PlayState::Play {
            ctx.request_repaint();
        }
    }
}

impl StudioApp {
    fn draw_tree(&mut self, ui: &mut egui::Ui, referent: rbx_dom_weak::Ref) {
        let Some(inst) = self.doc.dom.get_by_ref(referent) else { return; };
        let label = format!("{} ({})", inst.name, inst.class);
        let children = inst.children().to_vec();
        let selected = self.selected_ref == Some(referent);

        egui::CollapsingHeader::new(label)
            .default_open(referent == self.doc.dom.root_ref())
            .selected(selected)
            .show(ui, |ui| {
                if ui.button("Select").clicked() {
                    self.selected_ref = Some(referent);
                }
                for child in children {
                    self.draw_tree(ui, child);
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Nopsistudio",
        options,
        Box::new(|_cc| Ok(Box::new(StudioApp::default()))),
    )
}
