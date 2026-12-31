//! Sprite renderer shared by every platform.
//!
//! * `raster` bakes expensive things (illustrations, frames, text, blurred shadows) into pixmaps on the CPU.
//! * `atlas` packs those pixmaps into the layers of one array texture.
//! * `gpu` draws a frame: a list of quads that all sample that texture, in a single draw call.
pub mod atlas;
pub mod gpu;
pub mod raster;
pub mod soft;

pub use atlas::{Atlas, Sprite};
pub use gpu::{Frame, Gpu, Quad, Tf};
pub use wgpu;
