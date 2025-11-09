use eframe::egui;

mod breakout_game;
mod game_widget;

use breakout_game::{BreakoutGame, GameInput};
use game_widget::GameWidget;

// Black background
const APP_BG: egui::Color32 = egui::Color32::from_rgb(0, 0, 0);

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 540.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Breakout",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}

struct MyApp {
    game_controller: BreakoutGame,
    game_widget: GameWidget,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            game_controller: BreakoutGame::new(64, 64),
            game_widget: GameWidget::new(64, 64),
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set black background color
        let mut style = (*ctx.style()).clone();
        style.visuals.window_fill = APP_BG;
        style.visuals.panel_fill = APP_BG;
        ctx.set_style(style);

        // Handle input
        let input = ctx.input(|i| {
            let left = i.key_down(egui::Key::ArrowLeft) || i.key_down(egui::Key::A);
            let right = i.key_down(egui::Key::ArrowRight) || i.key_down(egui::Key::D);
            let space = i.key_pressed(egui::Key::Space);

            // Toggle effects with F1 and F2
            if i.key_pressed(egui::Key::F1) {
                self.game_widget.enable_distortion = !self.game_widget.enable_distortion;
            }
            if i.key_pressed(egui::Key::F2) {
                self.game_widget.enable_glow = !self.game_widget.enable_glow;
            }

            GameInput { left, right, space }
        });

        // Update game logic
        self.game_controller.update(input);

        // Render to game widget (including stats)
        self.game_controller.render(&mut self.game_widget);

        // Display UI - centered game widget only
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                self.game_widget.show(ui);
            });
        });

        // Request continuous repainting for game loop
        ctx.request_repaint();
    }
}
