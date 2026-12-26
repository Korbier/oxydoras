use std::cell::OnceCell;

pub struct RendererResource<T> {
    value: OnceCell<T>,
}

impl<T> RendererResource<T> {

    pub fn new() -> Self {
        Self {
            value: OnceCell::new(),
        }
    }

    pub fn from(value: T) -> Self {
        let resource = RendererResource::new();
        resource.init(value);
        resource
    }

    pub fn init(&self, value: T) {
        if self.value.set(value).is_err() {
            panic!("resource already initialized");
        }
    }

    pub fn get(&self) -> &T {
        self.value
            .get()
            .expect("resource not initialized")
    }

    pub fn get_mut(&mut self) -> &mut T {
        self.value
            .get_mut()
            .expect("resource not initialized")
    }

    pub fn take(&mut self) -> Option<T> {
        self.value.take()
    }

}