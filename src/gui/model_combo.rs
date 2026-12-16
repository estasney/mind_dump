use crate::gui::{DL_CHAR, GREEN};
use crate::model::ModelFile;
use eframe::emath::Align;
use eframe::epaint::text::LayoutJob;
use egui::{FontSelection, RichText, Style};

pub fn model_combo_option(model_file: &ModelFile) -> LayoutJob {
    let needs_download = !model_file.downloaded;
    let model_name = model_file.display_name();
    let mut layout_job = LayoutJob::default();
    let style = Style::default();
    RichText::new(model_name).append_to(
        &mut layout_job,
        &style,
        FontSelection::Default,
        Align::Center,
    );
    if needs_download {
        RichText::new(DL_CHAR).color(GREEN).append_to(
            &mut layout_job,
            &style,
            FontSelection::Default,
            Align::Center,
        );
    }
    layout_job
}
