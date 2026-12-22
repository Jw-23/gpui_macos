//! Bounded Retina-aware cache mapping symbol configurations to GPUI [`RenderImage`]s.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use gpui::RenderImage;
use gpui_macos_platform::{SymbolRasterRequest, rasterize_sf_symbol};
use image::{Frame, RgbaImage};
use parking_lot::Mutex;
use smallvec::smallvec;

const MAX_CACHED_SYMBOLS: usize = 512;

/// Hashable key uniquely identifying a rasterized SF Symbol texture.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SymbolCacheKey {
    /// SF Symbol name.
    pub name: String,
    /// Point size encoded as bits.
    pub point_size_bits: u32,
    /// Backing scale factor encoded as bits.
    pub scale_factor_bits: u32,
    /// Weight discriminant.
    pub weight: u8,
    /// Scale discriminant.
    pub symbol_scale: u8,
    /// Rendering mode discriminant.
    pub mode: u8,
    /// Encoded RGBA palette colors (`[r, g, b, a]` bytes each).
    pub colors: Vec<[u8; 4]>,
    /// Optional variable value encoded as bits.
    pub variable_value_bits: Option<u32>,
}

/// Thread-safe cache of rasterized SF Symbols.
#[derive(Default)]
pub struct SymbolCache {
    entries: Mutex<HashMap<SymbolCacheKey, Option<Arc<RenderImage>>>>,
}

impl SymbolCache {
    /// Creates an empty cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a cached [`RenderImage`] or rasterizes the SF Symbol on cache miss.
    pub fn get_or_render(
        &self,
        key: SymbolCacheKey,
        req: &SymbolRasterRequest<'_>,
    ) -> Option<Arc<RenderImage>> {
        if let Some(hit) = self.entries.lock().get(&key) {
            return hit.clone();
        }

        let rendered = rasterize_sf_symbol(req).and_then(|raster| {
            let buffer = RgbaImage::from_raw(raster.width, raster.height, raster.bgra_pixels)?;
            Some(Arc::new(RenderImage::new(smallvec![Frame::new(buffer)])))
        });

        let mut map = self.entries.lock();
        if map.len() >= MAX_CACHED_SYMBOLS {
            map.clear();
        }
        map.insert(key, rendered.clone());
        rendered
    }

    /// Drops all cached symbol textures.
    pub fn clear(&self) {
        self.entries.lock().clear();
    }
}

/// Global lazily initialized SF Symbol cache.
pub static GLOBAL_SYMBOL_CACHE: LazyLock<SymbolCache> = LazyLock::new(SymbolCache::new);

/// Clears the global SF Symbol texture cache.
pub fn clear_symbol_cache() {
    GLOBAL_SYMBOL_CACHE.clear();
}
