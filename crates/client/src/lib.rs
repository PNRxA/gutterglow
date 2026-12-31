//! Gutterglow in Godot. `demo.rs` runs a scene and hands every moment to one of the looks in `style/`.
mod demo;
pub mod kit;
pub mod style;

// gdext's entry point is an `unsafe impl`; the lint exception stays in this module.
#[allow(unsafe_code)]
mod entry {
    use godot::prelude::*;

    struct GutterglowExtension;

    #[gdextension]
    unsafe impl ExtensionLibrary for GutterglowExtension {}
}
