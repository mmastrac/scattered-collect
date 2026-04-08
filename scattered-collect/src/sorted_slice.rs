pub struct ScatteredSortedSlice<T: Ord> {
    _marker: core::marker::PhantomData<T>,
}

impl<T: Ord> ScatteredSortedSlice<T> {
    pub const fn new() -> Self {
        Self {
            _marker: core::marker::PhantomData,
        }
    }
}
