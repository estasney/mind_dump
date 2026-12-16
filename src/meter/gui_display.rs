use egui::Ui;

pub struct GuiDisplay;

impl GuiDisplay {
    pub fn display(&self, ui: &mut Ui, levels: Vec<f32>) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let bar_width = (rect.width() / levels.len() as f32).min(10.0);
        let bar_start_x = rect.right() - bar_width * levels.len() as f32;

        for (i, level) in levels.iter().enumerate() {
            let x = bar_start_x + i as f32 * bar_width;
            let bar_rect = egui::Rect::from_min_max(
                egui::Pos2::new(x, rect.bottom() - level * rect.height()),
                egui::Pos2::new(x + bar_width * 0.9, rect.bottom()),
            );
            painter.rect_filled(bar_rect, 0.0, egui::Color32::from_rgb(100, 200, 0));
        }
    }
}
