use crate::meter::fft_meter::DEFAULT_N_BANDS;
use egui::Ui;

pub struct GuiDisplay {
    n_bands: usize,
    min_height: f32,
    max_height: f32,
    data_min: usize,
    data_max: usize,
}

impl GuiDisplay {
    pub fn new(
        n_bands: usize,
        min_height: f32,
        max_height: f32,
        data_min: usize,
        data_max: usize,
    ) -> Self {
        Self {
            n_bands,
            min_height,
            max_height,
            data_min,
            data_max,
        }
    }

    fn scale_values(&self, fft_bin_energies: &Vec<usize>) -> Vec<f32> {
        let range = (self.data_max - self.data_min) as f32;
        let height_range = self.max_height - self.min_height;
        fft_bin_energies
            .iter()
            .map(|&value| self.min_height + (height_range) * (value - self.data_min) as f32 / range)
            .collect()
    }

    pub fn display(&self, ui: &mut Ui, fft_bin_energies: Vec<usize>) {
        let (rect, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        let min_bar_width = rect.width() / fft_bin_energies.len() as f32;
        let max_bar_width = 10.0;
        let bar_width = min_bar_width.min(max_bar_width);

        let r_right = rect.right();
        let r_bottom = rect.bottom();
        let bar_start_x = r_right - bar_width * fft_bin_energies.len() as f32;

        let fft_bin_energies = self.scale_values(&fft_bin_energies);
        for (i, &value) in fft_bin_energies.iter().enumerate() {
            let x = bar_start_x + i as f32 * bar_width;
            let y = r_bottom;
            let height = value * rect.height();

            let bar_rect = egui::Rect::from_min_max(
                egui::Pos2::new(x, y - height),
                egui::Pos2::new(x + bar_width * 0.9, y),
            );

            painter.rect_filled(bar_rect, 0.0, egui::Color32::from_rgb(100, 200, 0));
        }
    }
}

impl Default for GuiDisplay {
    fn default() -> Self {
        GuiDisplay::new(DEFAULT_N_BANDS, 0.0, 10.0, 0, 100)
    }
}
