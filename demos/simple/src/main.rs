use std::sync::{Arc, Mutex};

use egui::scroll_area::ScrollBarVisibility;
use egui::{CentralPanel, Id, Style, ViewportBuilder};
use egui_tool_windows::{ToolWindowAction, ToolWindows};
use shared::ExampleWindowState;

fn main() -> eframe::Result<()> {
    // run with `RUST_LOG=egui_tool_windows=trace` to see trace logs
    env_logger::init();

    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([1027.0, 768.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Tool windows",
        native_options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}

struct MyApp {
    inspection: bool,
    example_state: Arc<Mutex<ExampleWindowState>>,
    show_tool_window_2: bool,
    scrollable: bool,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            inspection: false,
            example_state: Arc::new(Mutex::new(ExampleWindowState::default())),
            show_tool_window_2: true,
            scrollable: false,
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Tool windows demo");
                ui.checkbox(&mut self.inspection, "🔍 Inspection");
            });
        });

        CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                egui::Frame::group(&Style::default())
                    .outer_margin(40.0)
                    .show(ui, |ui| {
                        if ui
                            .selectable_label(self.show_tool_window_2, "Show tool window 2")
                            .clicked()
                        {
                            self.show_tool_window_2 = !self.show_tool_window_2;
                        }

                        ui.checkbox(&mut self.scrollable, "Scrollable");

                        egui::ScrollArea::both()
                            .auto_shrink([false, false])
                            .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
                            .show(ui, |ui| {
                                ui.strong("Content inside a frame");

                                ui.weak(shared::LOREM_IPSUM);

                                let tool_window_1_id = Id::unique("table_tool_window_1");
                                let tool_window_2_id = Id::unique("table_tool_window_2");
                                let all_actions = ToolWindows::new()
                                    .scrollable(self.scrollable)
                                    .windows(ui, |builder| {
                                        builder
                                            .add_window(tool_window_1_id)
                                            .default_pos([50.0, 50.0])
                                            .default_size([400.0, 300.0])
                                            .show("Example table 1 (drag or collapse me)".to_string(), |ui| {
                                                ui.set_min_height(50.0);
                                                shared::draw_table(ui, "table_1");
                                            });

                                        if self.show_tool_window_2 {
                                            builder
                                                .add_window(tool_window_2_id)
                                                .closable(true)
                                                .default_pos([100.0, 100.0])
                                                .default_size([400.0, 300.0])
                                                .titlebar_content(|ui| {
                                                    ui.label("Custom UI");
                                                })
                                                .show(
                                                    "Example window 2 (drag or collapse me) - very very long title"
                                                        .to_string(),
                                                    {
                                                        let example_state_arc = self.example_state.clone();

                                                        move |ui| {
                                                            ui.set_min_height(50.0);

                                                            let mut example_state = example_state_arc.lock().unwrap();
                                                            shared::draw_example_window_contents_1(
                                                                ui,
                                                                &mut example_state,
                                                            );
                                                        }
                                                    },
                                                );
                                        }
                                    });

                                if !all_actions.is_empty() {
                                    println!("all_actions: {:?}", all_actions);
                                }
                                for (id, window_actions) in all_actions {
                                    if id.eq(&tool_window_2_id) {
                                        for action in window_actions {
                                            match action {
                                                ToolWindowAction::CloseRequested => {
                                                    self.show_tool_window_2 = false;
                                                }
                                            }
                                        }
                                    }
                                }
                            });
                    });
            });
        });

        // Inspection window
        let ctx = ui.ctx();
        egui::Window::new("🔍 Inspection")
            .open(&mut self.inspection)
            .vscroll(true)
            .show(ctx, |ui| {
                ctx.inspection_ui(ui);
            });
    }
}
