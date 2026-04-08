# scattered-collect

Linker-powered scatter/gather collections for Rust.

## Collections

 - ScatteredSlice: collection of sized items, gathered into a sorted slice
 - ScatteredSortedSlice: collection of sized items, gathered into a slice but sorted by a custom comparator

## Usage

```rust
use scattered_collect::{gather, scatter, ScatteredSlice};

#[gather]
pub static COLLECTION: ScatteredSlice<fn()> = ScatteredSlice::new();

#[scatter(COLLECTION)]