use crate::capture::{self, InputChoice};
use crate::gui::{model_combo, MindDumpApp};
use eframe::emath::Vec2b;
use egui::{Color32, Context, ScrollArea, Style};
use std::time::Duration;

impl eframe::App for MindDumpApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let mut select_model_index = None;
        let mut select_input = None;
        self.finish_loading();
        if self.loading.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                egui::Grid::new("model-grid")
                    .num_columns(2)
                    .spacing([40.0, 4.0])
                    .show(ui, |ui| {
                        ui.label("Model:");
                        ui.add_enabled_ui(self.loading.is_none(), |ui| {
                            egui::ComboBox::from_id_salt("Model")
                                .selected_text(self.model_file().display_name())
                                .show_ui(ui, |ui| {
                                    for (index, model_file) in self.model_files.iter().enumerate() {
                                        let is_selected = self.model_file_index == index;
                                        let layout_job =
                                            model_combo::model_combo_option(model_file);
                                        if ui.selectable_label(is_selected, layout_job).clicked() {
                                            select_model_index = Some(index);
                                        }
                                    }
                                });
                        });
                        ui.end_row();

                        ui.label("Microphone:");
                        ui.add_enabled_ui(!self.is_recording, |ui| {
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("Microphone")
                                    .selected_text(self.input.label())
                                    .show_ui(ui, |ui| {
                                        let choices = std::iter::once(InputChoice::SystemDefault)
                                            .chain(
                                                self.input_names
                                                    .iter()
                                                    .cloned()
                                                    .map(InputChoice::Named),
                                            );
                                        for choice in choices {
                                            let is_selected = self.input == choice;
                                            if ui
                                                .selectable_label(is_selected, choice.label())
                                                .clicked()
                                            {
                                                select_input = Some(choice);
                                            }
                                        }
                                    });
                                if ui.button("Refresh").clicked() {
                                    match capture::input_device_names() {
                                        Ok(names) => self.input_names = names,
                                        Err(error) => {
                                            self.recording_error = Some(error.to_string())
                                        }
                                    }
                                }
                            });
                        });
                        ui.end_row();
                    });
            });
        });

        egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            if let Some(error) = &self.model_error {
                ui.colored_label(Color32::LIGHT_RED, error);
                ui.label("Restart mind_dump to try again.");
                return;
            }
            if let Some(error) = &self.recording_error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            ui.horizontal(|ui| {
                if self.is_recording {
                    if ui.button("Stop recording").clicked() {
                        self.stop_recording();
                    }
                    self.fft_display
                        .display(ui, self.levels.lock().unwrap().clone());
                    ui.ctx().request_repaint();
                } else if self.loading.is_some() {
                    ui.spinner();
                    let action = if self.model_file().downloaded {
                        "Loading"
                    } else {
                        "Downloading"
                    };
                    ui.label(format!("{action} {}…", self.model_file().display_name()));
                } else if self.transcriber.is_none() {
                    if ui.button("Download model").clicked() {
                        self.start_loading();
                    }
                } else if ui.button("Start recording").clicked() {
                    self.start_recording();
                }
            });
        });

        let mut transcript_style = Style::default();
        transcript_style.spacing.item_spacing = egui::vec2(0.0, 0.0);

        egui::CentralPanel::default().show(ctx, |ui| {
            ScrollArea::vertical()
                .auto_shrink(Vec2b::new(false, true))
                .show(ui, |ui| {
                    for transcript in self.transcriptions.iter_mut() {
                        let response = transcript.display(ui);
                        if response.clicked() {
                            transcript.copy_text();
                        }
                    }
                });
        });

        if let Some(index) = select_model_index {
            self.set_model_file(index);
        }
        if let Some(choice) = select_input {
            self.input = choice;
            self.recording_error = None;
        }
    }
}
