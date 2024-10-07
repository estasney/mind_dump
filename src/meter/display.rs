pub trait FftMeterDisplay {
    fn display(&self, _: Vec<usize>);
    fn clear(&self);
}

