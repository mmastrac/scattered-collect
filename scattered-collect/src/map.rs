pub struct ScatteredMap<K, V> {}

#[macro_export]
#[doc(hidden)]
macro_rules! __scattered_map {
    () => {};
}

#[doc(hidden)]
pub use ::__scattered_map as ScatteredMap;
