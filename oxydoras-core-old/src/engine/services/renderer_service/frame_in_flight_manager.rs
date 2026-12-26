use crate::common::error::CoreError;

#[derive(Debug)]
pub struct FrameInFlightManager<T> {
    current_frame: usize,
    frames: Vec<T>,
}

impl<T> FrameInFlightManager<T> {
    pub fn new(frame_count: usize) -> Self {
        FrameInFlightManager {
            current_frame: 0,
            frames: Vec::with_capacity(frame_count),
        }
    }
}

impl<T> FrameInFlightManager<T> {

    pub fn create<F>(frame_count: usize, mut factory: F,) -> Result<Self, CoreError>
    where
        F: FnMut(usize) -> Result<T, CoreError>,
    {
        let mut frames = Vec::with_capacity(frame_count);

        for frame_index in 0..frame_count {
            frames.push(factory(frame_index)?);
        }

        Ok(Self {
            current_frame: 0,
            frames,
        })
    }

}

impl<T> FrameInFlightManager<T> {

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn current_frame(&self) -> usize {
        self.current_frame
    }

    pub fn next_frame(&mut self) {
        self.current_frame = (self.current_frame + 1) % self.frames.len();
    }

}

impl<T> FrameInFlightManager<T> {

    pub fn current(&self) -> &T {
        &self.frames[self.current_frame]
    }

    pub fn current_mut(&mut self) -> &mut T {
        &mut self.frames[self.current_frame]
    }

}

impl<T> FrameInFlightManager<T> {

    pub fn get(&self, index: usize) -> &T {
        &self.frames[index]
    }

    pub fn get_mut(&mut self, index: usize) -> &mut T {
        &mut self.frames[index]
    }

}

impl<'a, T> IntoIterator for &'a FrameInFlightManager<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.frames.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut FrameInFlightManager<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.frames.iter_mut()
    }
}
