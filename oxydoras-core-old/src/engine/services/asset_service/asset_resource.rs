#[derive(Debug)]
pub enum AssetResource<T> {
    Loading(String),
    Ready(T),
}