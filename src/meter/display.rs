pub trait FftMeterDisplay {
    fn display(&self, levels: Vec<f32>);
    fn clear(&self);
}
