# scattered-collect

Linker-powered scatter/gather collections for Rust.

Supports a number of collection types in (most) Rust environments, including
WASM and Miri.

## Collections

 - ScatteredReferencedSlice: collection of sized items, gathered into a sorted
   slice and available via reference at the declaration site
 - ScatteredSlice: collection of sized items, gathered into a sorted slice
 - ScatteredSortedSlice: collection of sized items, gathered into a slice but sorted by a custom comparator
 - ScatteredSortedReferencedSlice: collection of sized items, gathered into a
   sorted slice and available via reference at the declaration site
 
## Usage

```rust
use scattered_collect::{gather, scatter, ScatteredSlice};

#[gather]
pub static COLLECTION: ScatteredSlice<fn()> = ScatteredSlice::new();

#[scatter(COLLECTION)]
pub fn my_function() {
    println!("my_function");
}
```
