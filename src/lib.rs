//! https://github.com/hanba-gu1/my-compete-libs

pub mod bit;
pub mod frac;
pub mod functions;
pub mod graph;
pub mod input_ext;
pub mod iter_ext;
pub mod macros;
pub mod my_mod_int;
pub mod next_position;
pub mod slice_ext;
pub mod traits;

pub mod prelude {
    pub use crate::{
        slice_ext::SliceExt as _,
        iter_ext::IterExt as _,
        traits::*,
    };
}
