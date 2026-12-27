//! Which upscale model an enhancement uses. Each is its own tool in the shared AI layer, installed and bound on its
//! own, so a person can have one, the other or both.

use serde::{Deserialize, Serialize};

/// An upscale model RePixel offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpscaleModel {
    /// Real-ESRGAN General v3: small and fast, for photos that are a little soft.
    #[default]
    General,
    /// 4xBHI DAT2 real (DAT, a transformer): photos with fine natural texture (fur, foliage, landscapes), also with
    /// noise, blur and compression. The most detail and the slowest; needs a graphics card.
    Photo,
    /// 4xNomosWebPhoto RealPLKSR: trained on downscaled, recompressed web photos (blur, noise, JPEG and WebP
    /// artefacts). Slower; needs a graphics card.
    WebPhoto,
    /// Real-ESRGAN Anime v3: the General model's compact network trained for drawings, anime and cartoons.
    Art,
    /// 2x Text2HD (RealPLKSR, 2×): screenshots, scans and graphics with text. Needs a graphics card.
    Text,
    /// Real-ESRGAN x4plus (RRDBNet): the photo model's faster version, softer than [`UpscaleModel::Photo`]'s; about
    /// twice as fast. Not offered on its own: "Photo" runs it when [`PhotoVersion::Faster`] is chosen.
    PhotoFast,
    /// Kandinsky ImageSR 2.0: a one-step diffusion model that draws plausible new detail at 1×, 2× or 4×, at a
    /// strength from 0 to [`MAX_CREATIVITY`]. The most detail and by far the slowest (about 40 s a 1024-px tile on an
    /// M4, 45 s on an RTX 3070); a Mac with 16 GB of memory, or a Windows PC with 16 GB and a graphics card with 4 GB
    /// of its own. It can add features the picture never had. Chosen through
    /// commands and the command line; the panel offers it once its interface is built.
    FineDetail,
    /// Kandinsky ImageSR 2.0 Flash: the fine-detail model's light version, by the same publisher, with half the weights. It
    /// needs less of a PC's memory (8 GB) and draws about as well, a little weaker on small faces and small print at 4×. A
    /// very blurry photo stays soft at strength 4, so its strength starts at 6 ([`FineDetailVersion::usual_creativity`]).
    /// Not offered on its own: "Fine detail" runs it when [`FineDetailVersion::Light`] is chosen.
    FineDetailLight,
}

/// The strongest level of [`UpscaleModel::FineDetail`]'s strength.
pub const MAX_CREATIVITY: u8 = 8;

/// Which model "Photo" runs: a choice in Preferences, for the whole app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoVersion {
    /// The transformer (4xBHI DAT2 real): the most detail. Recommended.
    #[default]
    Detailed,
    /// Real-ESRGAN x4plus: about twice as fast, softer.
    Faster,
}

/// Which model "Fine detail" runs: chosen beside its download, for the whole app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FineDetailVersion {
    /// Kandinsky ImageSR 2.0: the most detail. Recommended where the computer has the memory for it.
    #[default]
    Full,
    /// Kandinsky ImageSR 2.0 Flash: for computers with less memory.
    Light,
}

impl FineDetailVersion {
    pub const ALL: [FineDetailVersion; 2] = [FineDetailVersion::Full, FineDetailVersion::Light];

    /// The model it is.
    pub fn model(self) -> UpscaleModel {
        match self {
            FineDetailVersion::Full => UpscaleModel::FineDetail,
            FineDetailVersion::Light => UpscaleModel::FineDetailLight,
        }
    }

    /// The strength it runs at when none is chosen: the publisher's default for the full version, and more for the light
    /// one, which leaves a very blurry photo soft at that (docs/progress/2026-12-26-fine-detail-light.md).
    pub fn usual_creativity(self) -> u8 {
        match self {
            FineDetailVersion::Full => 4,
            FineDetailVersion::Light => 6,
        }
    }

    /// The version `model` is; `None` for a model that is not Fine detail's.
    pub fn of(model: UpscaleModel) -> Option<FineDetailVersion> {
        FineDetailVersion::ALL.into_iter().find(|v| v.model() == model)
    }
}

impl UpscaleModel {
    /// Every model a person picks from, in the order they are offered.
    pub const ALL: [UpscaleModel; 6] =
        [UpscaleModel::General, UpscaleModel::Photo, UpscaleModel::WebPhoto, UpscaleModel::Art, UpscaleModel::Text, UpscaleModel::FineDetail];

    /// The short English name the interface translates.
    pub fn label(self) -> &'static str {
        match self {
            UpscaleModel::General => "General",
            UpscaleModel::Photo => "Photo",
            UpscaleModel::WebPhoto => "Web photo",
            UpscaleModel::Art => "Art",
            UpscaleModel::Text => "Text",
            UpscaleModel::PhotoFast => "Photo (faster)",
            UpscaleModel::FineDetail => "Fine detail",
            UpscaleModel::FineDetailLight => "Fine detail (light)",
        }
    }

    /// Every model RePixel can run: the ones offered and the versions behind them.
    pub const EVERY: [UpscaleModel; 8] = [
        UpscaleModel::General,
        UpscaleModel::Photo,
        UpscaleModel::WebPhoto,
        UpscaleModel::Art,
        UpscaleModel::Text,
        UpscaleModel::PhotoFast,
        UpscaleModel::FineDetail,
        UpscaleModel::FineDetailLight,
    ];

    /// The model that runs for this choice: "Photo" and "Fine detail" are the version chosen of each.
    pub fn resolve(self, photo: PhotoVersion, fine_detail: FineDetailVersion) -> UpscaleModel {
        match self {
            UpscaleModel::Photo if photo == PhotoVersion::Faster => UpscaleModel::PhotoFast,
            UpscaleModel::FineDetail => fine_detail.model(),
            model => model,
        }
    }

    /// Whether this is the fine-detail model, in either version.
    pub fn is_fine_detail(self) -> bool {
        FineDetailVersion::of(self).is_some()
    }

    /// The choice offered that this model answers for: "Photo" for its faster version, "Fine detail" for its light one.
    pub fn offered(self) -> UpscaleModel {
        match self {
            UpscaleModel::PhotoFast => UpscaleModel::Photo,
            UpscaleModel::FineDetailLight => UpscaleModel::FineDetail,
            model => model,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_json_form_is_snake_case() {
        assert_eq!(serde_json::to_string(&UpscaleModel::WebPhoto).unwrap(), r#""web_photo""#);
        assert_eq!(serde_json::from_str::<UpscaleModel>(r#""general""#).unwrap(), UpscaleModel::General);
    }
}
