use crate::gui::{CHECK_CHAR, CLIPBOARD_CHAR, GREEN};
use egui::{Color32, Frame, Layout, Response, RichText, Rounding, Ui};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct Transcription {
    pub text: String,
    pub index: usize,
    pub last_copied: Option<Instant>,
}

impl Transcription {
    pub fn new(text: String, index: usize) -> Self {
        Transcription {
            text,
            index,
            last_copied: None,
        }
    }
    pub fn copy_text(&mut self) {
        self.last_copied = Some(Instant::now());
        let mut clipboard = arboard::Clipboard::new().unwrap();
        clipboard.set_text(self.text.clone()).unwrap();
    }

    fn get_icon(&self) -> RichText {
        if let Some(last_copied) = self.last_copied {
            let elapsed = last_copied.elapsed();
            if elapsed.as_secs() < 2 {
                RichText::new(CHECK_CHAR).color(GREEN)
            } else {
                RichText::new(CLIPBOARD_CHAR).color(Color32::BLACK)
            }
        } else {
            RichText::new(CLIPBOARD_CHAR).color(Color32::BLACK)
        }
    }

    pub fn display(&mut self, ui: &mut Ui) -> Response {
        Frame::none()
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(3.0, Color32::BLACK))
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::vec2(10.0, 10.0))
            .outer_margin(egui::vec2(0.0, 0.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Split 90% of the width for the text and 10% for the button
                    let available_width = ui.available_width() * 0.9;
                    let button_char = self.get_icon();

                    ui.allocate_ui_with_layout(
                        egui::vec2(available_width, ui.available_height()),
                        Layout::top_down(egui::Align::Min),
                        |ui| ui.label(RichText::new(self.text.clone()).color(Color32::BLACK)),
                    );
                    ui.with_layout(Layout::left_to_right(egui::Align::Min), |ui| {
                        ui.allocate_ui(ui.available_size_before_wrap(), |ui| {
                            if ui.button(button_char).clicked() {
                                self.copy_text();
                            }
                        });
                    });
                });
            })
            .response
    }
}
