use std::sync::{Arc, Mutex};

use egui::scroll_area::ScrollBarVisibility;
use egui::{CentralPanel, Id, ViewportBuilder};
use egui_dock::egui::{Ui, WidgetText};
use egui_dock::{DockArea, DockState, NodeIndex, Style};
use egui_tool_windows::ToolWindows;
use shared::ExampleWindowState;

fn main() -> eframe::Result<()> {
    // run with `RUST_LOG=egui_tool_windows=trace` to see trace logs
    env_logger::init();

    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([1027.0, 768.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Inside_dock demo - using egui_tool_windows inside egui_dock tabs/windows",
        native_options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}

struct Tab {
    name: &'static str,
    kind: TabKind,
}

enum TabKind {
    Table1,
    Example1 {
        state: Arc<Mutex<ExampleWindowState>>,
    },
    ToolWindows {
        state: Arc<Mutex<ExampleWindowState>>,
        salt: &'static str,
        scrollable: bool,
    },
}

struct MyApp {
    inspection: bool,
    tree: DockState<Tab>,
}

impl Default for MyApp {
    fn default() -> Self {
        let mut tree = DockState::new(vec![Tab {
            name: "Scrollable tool windows in a tab",
            kind: TabKind::ToolWindows {
                state: Arc::new(Mutex::new(ExampleWindowState::default())),
                salt: "tab 1",
                scrollable: true,
            },
        }]);

        // You can modify the tree before constructing the dock
        let [a, _b] = tree
            .main_surface_mut()
            .split_left(NodeIndex::root(), 0.3, vec![Tab {
                name: "Example Table",
                kind: TabKind::Table1,
            }]);
        let [_, _] = tree
            .main_surface_mut()
            .split_below(a, 0.7, vec![Tab {
                name: "Example Controls",
                kind: TabKind::Example1 {
                    state: Arc::new(Mutex::new(ExampleWindowState::default())),
                },
            }]);
        let _ = tree.add_window(vec![
            Tab {
                name: "Tool windows in initially floating dock window",
                kind: TabKind::ToolWindows {
                    state: Arc::new(Mutex::new(ExampleWindowState::default())),
                    salt: "tab 4",
                    scrollable: false,
                },
            },
            Tab {
                name: "Example Table",
                kind: TabKind::Table1,
            },
        ]);

        Self {
            inspection: false,
            tree,
        }
    }
}

impl TabKind {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        match self {
            TabKind::Table1 => {
                shared::draw_table(ui, "table_1");
            }
            TabKind::Example1 {
                state,
            } => {
                let mut example_state = state.lock().unwrap();
                shared::draw_example_window_contents_1(ui, &mut example_state);
            }
            TabKind::ToolWindows {
                state,
                salt,
                scrollable,
            } => {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| {
                        ui.checkbox(scrollable, "Scrollable mode");

                        // using a block to make sure the state guard is dropped
                        {
                            let mut example_state = state.lock().unwrap();
                            shared::draw_example_window_contents_1(ui, &mut example_state);
                        }

                        shared::draw_table(ui, "table_2");
                        ToolWindows::new()
                            .scrollable(*scrollable)
                            .windows(ui, |builder| {
                                builder
                                    .add_window(Id::unique("table_tool_window_1").with(*salt))
                                    .default_pos([50.0, 50.0])
                                    .default_size([400.0, 300.0])
                                    .show("Example table 1 (drag or collapse me)".to_string(), |ui| {
                                        shared::draw_table(ui, "table_3");
                                    });

                                builder
                                    .add_window(Id::unique("controls_tool_window_1").with(*salt))
                                    .default_pos([100.0, 100.0])
                                    .default_size([400.0, 300.0])
                                    .show(
                                        "Example table 2 (drag or collapse me) - very very long title".to_string(),
                                        {
                                            let example_state_arc = state.clone();

                                            move |ui| {
                                                let mut example_state = example_state_arc.lock().unwrap();
                                                shared::draw_example_window_contents_1(ui, &mut example_state);
                                            }
                                        },
                                    );
                            });
                    });
            }
        }
    }
}

struct TabViewer {}

impl egui_dock::TabViewer for TabViewer {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Self::Tab) -> Id {
        Id::unique(self.title(tab).text())
    }

    fn title(&mut self, tab: &mut Self::Tab) -> WidgetText {
        (&*tab.name).into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        ui.push_id(ui.scope_id().with(tab.name), |ui| {
            tab.kind.ui(ui);
        });
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        egui::Panel::top("top_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.inspection, "🔍 Inspection");
            });
        });

        let response = CentralPanel::default().show(ui, |ui| {
            ui.label("Example tool windows with egui_dock!");

            DockArea::new(&mut self.tree)
                .style(Style::from_egui(ui.style().as_ref()))
                .show_inside(ui, &mut TabViewer {});
        });

        let central_panel_rect = response.response.rect;

        // Inspection window
        egui::Window::new("🔍 Inspection")
            .open(&mut self.inspection)
            .constrain_to(central_panel_rect)
            .vscroll(true)
            .show(&ctx, |ui| {
                ctx.inspection_ui(ui);
            });
    }
}
