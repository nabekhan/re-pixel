//! The two published sizes of Kandinsky ImageSR 2.0, and the files of each.
//!
//! The light version is the publisher's own (Kandinsky ImageSR 2.0 Flash, MIT): the same model with blocks taken out and
//! narrowed, 2.2 GB in 8 bits instead of 4.2, and attention over each token's neighbourhood instead of the whole tile. Both
//! run with the same VAE, whose one file they share.

use crate::{CONFIG_FILE, MODEL_ID, MODEL_LABEL, QUANTIZED_FILE, TRANSFORMER_FILE};
use std::path::Path;

/// What the light version's file names begin with.
const LIGHT_PREFIX: &str = "kandinsky-imagesr-2.0-flash";

/// A published size of the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Version {
    /// Kandinsky ImageSR 2.0: 4 billion parameters.
    Full,
    /// Kandinsky ImageSR 2.0 Flash: 2 billion parameters, for computers with less memory.
    Light,
}

impl Version {
    pub const ALL: [Version; 2] = [Version::Full, Version::Light];

    /// The version a transformer file is, by its name (RePixel names the files it installs).
    pub fn of(transformer: &Path) -> Version {
        let light = transformer.file_name().is_some_and(|n| n.to_string_lossy().starts_with(LIGHT_PREFIX));
        if light { Version::Light } else { Version::Full }
    }

    /// The model id.
    pub fn model_id(self) -> &'static str {
        match self {
            Version::Full => MODEL_ID,
            Version::Light => LIGHT_PREFIX,
        }
    }

    /// The model's name for people (the credit line, not an interface label).
    pub fn label(self) -> &'static str {
        match self {
            Version::Full => MODEL_LABEL,
            Version::Light => "Kandinsky ImageSR 2.0 Flash, by Kandinsky Lab",
        }
    }

    /// The publisher's transformer file (BF16), renamed.
    pub fn transformer_file(self) -> &'static str {
        match self {
            Version::Full => TRANSFORMER_FILE,
            Version::Light => "kandinsky-imagesr-2.0-flash-transformer.safetensors",
        }
    }

    /// RePixel's 8-bit transformer file, the one an install keeps.
    pub fn quantized_file(self) -> &'static str {
        match self {
            Version::Full => QUANTIZED_FILE,
            Version::Light => "kandinsky-imagesr-2.0-flash-transformer-q8.safetensors",
        }
    }

    /// The transformer's configuration.
    pub fn config_file(self) -> &'static str {
        match self {
            Version::Full => CONFIG_FILE,
            Version::Light => "kandinsky-imagesr-2.0-flash-transformer.json",
        }
    }
}
