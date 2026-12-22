//! Native macOS implementation using `objc2-app-kit` and `objc2-core-graphics`.

use std::ffi::c_void;

use gpui_macos_theme::AccentColor;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSColor, NSCompositingOperation, NSFontWeightBlack, NSFontWeightBold, NSFontWeightHeavy,
    NSFontWeightLight, NSFontWeightMedium, NSFontWeightRegular, NSFontWeightSemibold,
    NSFontWeightThin, NSFontWeightUltraLight, NSGraphicsContext, NSImage,
    NSImageSymbolConfiguration, NSImageSymbolScale,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo, CGImageByteOrderInfo,
};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString, NSUserDefaults};

use crate::{
    PlatformRenderingMode, PlatformSymbolScale, PlatformSymbolWeight, RasterizedSymbol,
    SymbolRasterRequest, SymbolRgba,
};

/// Reads whether macOS is currently configured for Dark appearance.
pub fn system_is_dark() -> bool {
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str("AppleInterfaceStyle");
    defaults
        .stringForKey(&key)
        .map(|s| s.to_string().eq_ignore_ascii_case("Dark"))
        .unwrap_or(false)
}

/// Reads the user's configured macOS system accent color.
pub fn system_accent_color() -> AccentColor {
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str("AppleAccentColor");
    let Some(obj) = defaults.objectForKey(&key) else {
        return AccentColor::Blue;
    };
    // `AppleAccentColor` is an NSNumber with integer values:
    // -1 Graphite, 0 Red, 1 Orange, 2 Yellow, 3 Green, 4 Blue, 5 Purple, 6 Pink.
    let val = defaults.integerForKey(&key);
    let _ = obj;
    match val {
        -1 => AccentColor::Graphite,
        0 => AccentColor::Red,
        1 => AccentColor::Orange,
        2 => AccentColor::Yellow,
        3 => AccentColor::Green,
        5 => AccentColor::Purple,
        6 => AccentColor::Pink,
        _ => AccentColor::Blue,
    }
}

/// Rasterizes a genuine macOS SF Symbol via AppKit into a premultiplied BGRA buffer.
pub fn rasterize_sf_symbol(req: &SymbolRasterRequest<'_>) -> Option<RasterizedSymbol> {
    let symbol_name = NSString::from_str(req.name);
    let accessibility = req.accessibility_description.map(NSString::from_str);

    let base_image = match req.variable_value {
        Some(value) => NSImage::imageWithSystemSymbolName_variableValue_accessibilityDescription(
            &symbol_name,
            f64::from(value.clamp(0.0, 1.0)),
            accessibility.as_deref(),
        ),
        None => NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &symbol_name,
            accessibility.as_deref(),
        ),
    }?;

    let ns_weight = unsafe {
        match req.weight {
            PlatformSymbolWeight::UltraLight => NSFontWeightUltraLight,
            PlatformSymbolWeight::Thin => NSFontWeightThin,
            PlatformSymbolWeight::Light => NSFontWeightLight,
            PlatformSymbolWeight::Regular => NSFontWeightRegular,
            PlatformSymbolWeight::Medium => NSFontWeightMedium,
            PlatformSymbolWeight::Semibold => NSFontWeightSemibold,
            PlatformSymbolWeight::Bold => NSFontWeightBold,
            PlatformSymbolWeight::Heavy => NSFontWeightHeavy,
            PlatformSymbolWeight::Black => NSFontWeightBlack,
        }
    };

    let ns_scale = match req.symbol_scale {
        PlatformSymbolScale::Small => NSImageSymbolScale::Small,
        PlatformSymbolScale::Medium => NSImageSymbolScale::Medium,
        PlatformSymbolScale::Large => NSImageSymbolScale::Large,
    };

    let base_config = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
        f64::from(req.point_size),
        ns_weight,
        ns_scale,
    );

    let color_config: Option<Retained<NSImageSymbolConfiguration>> = match &req.rendering_mode {
        PlatformRenderingMode::Monochrome(c) => {
            // For monochrome we apply a single-color palette so AppKit renders the exact hue
            // directly into the bitmap without needing a second tint pass.
            let ns_color = to_ns_color(*c);
            let colors = NSArray::from_retained_slice(&[ns_color]);
            Some(NSImageSymbolConfiguration::configurationWithPaletteColors(
                &colors,
            ))
        }
        PlatformRenderingMode::Hierarchical(c) => {
            let ns_color = to_ns_color(*c);
            Some(NSImageSymbolConfiguration::configurationWithHierarchicalColor(&ns_color))
        }
        PlatformRenderingMode::Palette(palette) if !palette.is_empty() => {
            let ns_colors: Vec<Retained<NSColor>> =
                palette.iter().copied().map(to_ns_color).collect();
            let colors = NSArray::from_retained_slice(&ns_colors);
            Some(NSImageSymbolConfiguration::configurationWithPaletteColors(
                &colors,
            ))
        }
        PlatformRenderingMode::Palette(_) => None,
        PlatformRenderingMode::Multicolor => {
            Some(NSImageSymbolConfiguration::configurationPreferringMulticolor())
        }
    };

    let final_config = match color_config {
        Some(cc) => base_config.configurationByApplyingConfiguration(&cc),
        None => base_config,
    };

    let configured = base_image.imageWithSymbolConfiguration(&final_config)?;
    let img_size = configured.size();
    let logical_w = img_size.width.max(req.point_size as f64);
    let logical_h = img_size.height.max(req.point_size as f64);

    // Add a small 2pt pad so wide/bold strokes never clip at the texture edge.
    let pad = 2.0_f64;
    let canvas_w = (logical_w + pad * 2.0).ceil();
    let canvas_h = (logical_h + pad * 2.0).ceil();
    let scale = f64::from(req.scale_factor.max(1.0));
    let pixel_w = (canvas_w * scale).ceil().max(1.0) as usize;
    let pixel_h = (canvas_h * scale).ceil().max(1.0) as usize;
    let bytes_per_row = pixel_w * 4;

    let mut bgra_pixels = vec![0u8; bytes_per_row * pixel_h];
    let color_space = CGColorSpace::new_device_rgb()?;
    let bitmap_info = CGImageByteOrderInfo::Order32Little.0 | CGImageAlphaInfo::PremultipliedFirst.0;

    let cg_ctx = unsafe {
        CGBitmapContextCreate(
            bgra_pixels.as_mut_ptr().cast::<c_void>(),
            pixel_w,
            pixel_h,
            8,
            bytes_per_row,
            Some(&color_space),
            bitmap_info,
        )
    }?;

    CGContext::scale_ctm(Some(&cg_ctx), scale, scale);

    let ns_ctx = NSGraphicsContext::graphicsContextWithCGContext_flipped(&cg_ctx, false);
    let prev_ctx = NSGraphicsContext::currentContext();
    NSGraphicsContext::setCurrentContext(Some(&ns_ctx));

    let draw_x = (canvas_w - img_size.width) * 0.5;
    let draw_y = (canvas_h - img_size.height) * 0.5;
    let dst_rect = NSRect::new(
        NSPoint::new(draw_x, draw_y),
        NSSize::new(img_size.width, img_size.height),
    );
    let src_rect = NSRect::new(NSPoint::new(0.0, 0.0), img_size);

    configured.drawInRect_fromRect_operation_fraction(
        dst_rect,
        src_rect,
        NSCompositingOperation::SourceOver,
        1.0,
    );

    NSGraphicsContext::setCurrentContext(prev_ctx.as_deref());

    Some(RasterizedSymbol {
        width: pixel_w as u32,
        height: pixel_h as u32,
        bgra_pixels,
    })
}

#[inline]
fn to_ns_color(c: SymbolRgba) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(
        f64::from(c.r),
        f64::from(c.g),
        f64::from(c.b),
        f64::from(c.a),
    )
}
