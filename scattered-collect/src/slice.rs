pub struct ScatteredSlice<T: Ord> {
    _marker: core::marker::PhantomData<T>,
}

impl<T: Ord> ScatteredSlice<T> {
    pub const fn new() -> Self {
        Self {
            _marker: core::marker::PhantomData,
        }
    }
}
