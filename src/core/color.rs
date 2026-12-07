// Adapted from "Ray Tracing in One Weekend" by Peter Shirley, Trevor David Black
// and Steve Hollasch: https://raytracing.github.io/books/RayTracingInOneWeekend.html

use image::Rgba;

pub use super::Vec3 as Color;

/// Encodes a linear color as an 8-bit RGBA pixel.
///
/// Order follows the MP spec: clamp linear RGB to [0,1], apply the sRGB
/// transfer function, then quantize. `alpha` is coverage (fraction of
/// samples that hit something) and is never gamma-encoded.
pub fn to_rgba8(linear: Color, alpha: f32) -> Rgba<u8> {
    let Color(r, g, b) = linear;
    let [r, g, b] = [r, g, b].map(|channel| linear_to_srgb(channel.clamp(0.0, 1.0)));
    // Truncate rather than round: the spec's ray-sun debug pixel (linear 0.5433)
    // expects 194, which is 194.6 truncated.
    Rgba([r, g, b, alpha.clamp(0.0, 1.0)].map(|channel| (channel * 255.0) as u8))
}

/// Linear [0,1] → sRGB-encoded [0,1] (IEC 61966-2-1 transfer function).
/// Same as `linear_to_srgb` in my mp_rasterizer.
fn linear_to_srgb(linear: f32) -> f32 {
    if linear <= 0.0031308 {
        12.92 * linear
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}
