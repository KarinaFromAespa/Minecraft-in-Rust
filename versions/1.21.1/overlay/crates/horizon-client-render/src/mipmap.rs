//! `MipmapGenerator`: the mip levels of a sprite, as 1.21.1 does them.
//!
//! 1.21.1 has no mipmap strategies, no solidify, no alpha-coverage scaling
//! and no dithering: `MipmapGenerator.generateMipLevels` downsamples each
//! level from the one above with `alphaBlend`, a 2.2-gamma (`POW22`)
//! average that skips fully transparent texels when the base image has
//! any, and drops the alpha to zero when the blend leaves it under
//! `ALPHA_CUTOUT_CUTOFF` (96). The 1.21.2 form is identical bar renames
//! (`getPixelRGBA`/`setPixelRGBA` became `getPixel`/`setPixel`, the manual
//! pack became `ARGB.color`, `>> 24` became `ARGB.alpha`).
//!
//! The `Settings`/`Strategy` knobs below are the 26.3 form's API, kept so
//! the sprite/atlas callers keep compiling; 1.21.1 ignores them — every
//! sprite goes through the same `alphaBlend`.

/// `MipmapStrategy`, from the texture's `.mcmeta` `texture` section.
///
/// 1.21.1 has no mipmap strategies; kept so the callers that read `.mcmeta`
/// keep compiling. `generate` ignores the value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strategy {
    #[default]
    Auto,
    Mean,
    Cutout,
    StrictCutout,
    DarkCutout,
}
impl Strategy {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "auto" => Self::Auto,
            "mean" => Self::Mean,
            "cutout" => Self::Cutout,
            "strict_cutout" => Self::StrictCutout,
            "dark_cutout" => Self::DarkCutout,
            _ => return None,
        })
    }
}

/// How a sprite's mips are made: its `.mcmeta` `texture` section, whether
/// it has a fully transparent pixel and whether it is an `item/` sprite.
///
/// 1.21.1 ignores every field but `native_size` (see [`generate`]):
/// the blend is always `alphaBlend`, with transparency read off the base
/// image itself, as `generateMipLevels` does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Settings {
    /// Original square frame edge, before fitting the sprite into the array.
    /// Zero means the supplied image is already at its native size.
    pub native_size: u32,
    pub strategy: Strategy,
    pub alpha_cutoff_bias: f32,
    pub has_transparent: bool,
    pub item: bool,
    /// Whether a high-resolution cutout's small levels are dithered.
    /// 1.21.1 has no dithering; kept so the settings callers keep compiling.
    pub dither_cutouts: bool,
}

/// The `ditherCutoutMips` setting, for textures loaded from now on.
///
/// 1.21.1 has no dithering; kept so the options callers keep compiling.
static DITHER_CUTOUTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Sets `ditherCutoutMips`; true if that changes it, when the textures must load again.
pub fn set_dither_cutouts(on: bool) -> bool {
    DITHER_CUTOUTS.swap(on, std::sync::atomic::Ordering::Relaxed) != on
}

/// The `ditherCutoutMips` setting.
pub fn dither_cutouts() -> bool {
    DITHER_CUTOUTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// A square or rectangular RGBA8 image, rows top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 4]>,
}
impl Image {
    fn resized(&self, size: u32) -> Self {
        Self {
            width: size,
            height: size,
            pixels: (0..size * size)
                .map(|i| self.get(i % size * self.width / size, i / size * self.height / size))
                .collect(),
        }
    }
    fn get(&self, x: u32, y: u32) -> [u8; 4] {
        self.pixels[(x + y * self.width) as usize]
    }
    fn set(&mut self, x: u32, y: u32, p: [u8; 4]) {
        self.pixels[(x + y * self.width) as usize] = p;
    }
}

/// `MipmapGenerator.ALPHA_CUTOUT_CUTOFF`: a blended alpha under this is
/// dropped to fully transparent.
const ALPHA_CUTOUT_CUTOFF: u8 = 96;

/// `MipmapGenerator.POW22`: `(i / 255)^2.2` per channel value, as floats.
fn pow22() -> &'static [f32; 256] {
    static TABLE: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            horizon_core::jmath::pow(f64::from(i as f32 / 255.0), 2.2) as f32
        })
    })
}

/// `MipmapGenerator.getPow22`: the table entry for a channel value.
fn get_pow22(value: u8) -> f32 {
    pow22()[value as usize]
}

/// `MipmapGenerator.hasTransparentPixel`: any texel fully transparent.
fn has_transparent_pixel(image: &Image) -> bool {
    image.pixels.iter().any(|p| p[3] == 0)
}

/// `MipmapGenerator.gammaBlend`: the 2.2-gamma mean of one channel of four
/// texels. The four `POW22` values add as floats, the mean is taken in
/// double, `pow(mean, 1 / 2.2)` is rounded back to float, then scaled by
/// 255 and truncated.
fn gamma_blend(c: [[u8; 4]; 4], channel: usize) -> u8 {
    let sum = ((get_pow22(c[0][channel]) + get_pow22(c[1][channel]))
        + get_pow22(c[2][channel]))
        + get_pow22(c[3][channel]);
    let v =
        horizon_core::jmath::pow(f64::from(sum) * 0.25, 0.45454545454545453) as f32;
    (f64::from(v) * 255.0) as u8
}

/// `MipmapGenerator.alphaBlend`: the four texels' blend. Without a
/// transparent texel in the base image every texel counts, per channel
/// (`gammaBlend`); with one, only the opaque texels count, each channel's
/// sum still divided by four, and an alpha under [`ALPHA_CUTOUT_CUTOFF`]
/// becomes zero.
fn alpha_blend(c: [[u8; 4]; 4], has_transparent: bool) -> [u8; 4] {
    if !has_transparent {
        return [
            gamma_blend(c, 0),
            gamma_blend(c, 1),
            gamma_blend(c, 2),
            gamma_blend(c, 3),
        ];
    }
    let mut total = [0.0f32; 4];
    for p in c.iter().filter(|p| p[3] != 0) {
        for k in 0..4 {
            total[k] += get_pow22(p[k]);
        }
    }
    let mut out = [0u8; 4];
    for k in 0..4 {
        let scaled = total[k] / 4.0;
        out[k] =
            (horizon_core::jmath::pow(f64::from(scaled), 0.45454545454545453) * 255.0) as u8;
    }
    if out[3] < ALPHA_CUTOUT_CUTOFF {
        out[3] = 0;
    }
    out
}

/// `MipmapGenerator.generateMipLevels` from the base image (`levels` mips
/// below it).
///
/// Array-only enlargement is not vanilla — 1.21.1 has no such concept — but
/// the array texture upscales sprites above their native size, so the chain
/// at and below `native_size` is vanilla's (the base resized to native,
/// then downsampled) and the levels above it are nearest-neighbour upscales
/// of that native base.
pub fn generate(base: Image, levels: u32, settings: Settings) -> Vec<Image> {
    let native = settings.native_size;
    if native.is_power_of_two()
        && native < base.width
        && base.width == base.height
        && base.width.is_power_of_two()
    {
        let extra = (base.width / native).ilog2();
        let mut mips =
            generate_native(base.resized(native), levels.saturating_sub(extra));
        let mut out: Vec<_> = (0..extra.min(levels + 1))
            .map(|level| mips[0].resized(base.width >> level))
            .collect();
        if levels >= extra {
            out.append(&mut mips);
        }
        return out;
    }
    generate_native(base, levels)
}

fn generate_native(base: Image, levels: u32) -> Vec<Image> {
    let has_transparent = has_transparent_pixel(&base);
    let mut out = vec![base];
    for _ in 1..=levels {
        let last = out.last().expect("the base level");
        let (width, height) = (last.width >> 1, last.height >> 1);
        let mut data = Image {
            width,
            height,
            pixels: vec![[0; 4]; (width * height) as usize],
        };
        for x in 0..width {
            for y in 0..height {
                let c = [
                    last.get(x * 2, y * 2),
                    last.get(x * 2 + 1, y * 2),
                    last.get(x * 2, y * 2 + 1),
                    last.get(x * 2 + 1, y * 2 + 1),
                ];
                data.set(x, y, alpha_blend(c, has_transparent));
            }
        }
        out.push(data);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(width: u32, pixels: Vec<[u8; 4]>) -> Image {
        let height = pixels.len() as u32 / width;
        Image {
            width,
            height,
            pixels,
        }
    }

    #[test]
    fn opaque_levels_average_in_2_2_gamma() {
        // A red channel of [0, 0, 0, 255] blends to 135: the 2.2-gamma mean,
        // not the 137 the sRGB mean gave.
        let base = image(
            2,
            vec![
                [0, 10, 20, 255],
                [0, 10, 20, 255],
                [0, 10, 20, 255],
                [255, 10, 20, 255],
            ],
        );
        let mips = generate(base, 1, Settings::default());
        assert_eq!(mips.len(), 2);
        assert_eq!(mips[1].pixels, vec![[135, 10, 20, 255]]);
    }

    #[test]
    fn a_mostly_transparent_block_drops_its_alpha_under_the_cutoff() {
        // One texel at alpha 128 among transparent ones: the blend's alpha
        // is 68, under ALPHA_CUTOUT_CUTOFF (96), so the mip texel is fully
        // transparent, while its colour still comes from that one texel.
        let base = image(
            2,
            vec![
                [200, 100, 50, 128],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ],
        );
        let mips = generate(base, 1, Settings::default());
        assert_eq!(mips[1].pixels, vec![[106, 53, 26, 0]]);
    }

    #[test]
    fn transparent_texels_do_not_count_towards_the_blend() {
        // Two opaque texels, two transparent: the colour is the two opaque
        // texels' blend (135), the alpha their gamma mean (186).
        let base = image(
            2,
            vec![
                [255, 255, 255, 255],
                [0, 0, 0, 255],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ],
        );
        let mips = generate(base, 1, Settings::default());
        assert_eq!(mips[1].pixels, vec![[135, 135, 135, 186]]);
    }

    #[test]
    fn a_uniform_block_keeps_its_colour() {
        let base = image(2, vec![[128, 64, 200, 255]; 4]);
        let mips = generate(base, 1, Settings::default());
        assert_eq!(mips[1].pixels, vec![[128, 64, 200, 255]]);
    }

    #[test]
    fn levels_chain_from_the_level_above_with_the_base_transparency() {
        let base = image(
            4,
            vec![
                [255, 0, 0, 255],
                [0, 255, 0, 255],
                [0, 0, 255, 255],
                [255, 255, 0, 255],
                [0, 0, 0, 0],
                [255, 255, 255, 255],
                [128, 128, 128, 255],
                [0, 0, 0, 255],
                [10, 20, 30, 255],
                [40, 50, 60, 255],
                [70, 80, 90, 255],
                [100, 110, 120, 255],
                [200, 0, 100, 128],
                [0, 200, 100, 255],
                [100, 0, 200, 0],
                [50, 50, 50, 255],
            ],
        );
        let mips = generate(base, 2, Settings::default());
        assert_eq!(mips.len(), 3);
        assert_eq!(
            mips[1].pixels,
            vec![
                [186, 186, 135, 223],
                [148, 148, 148, 255],
                [107, 109, 79, 231],
                [67, 74, 80, 223],
            ]
        );
        assert_eq!(mips[2].pixels, vec![[135, 137, 115, 233]]);
    }

    #[test]
    fn zero_levels_returns_the_base_alone() {
        let base = image(2, vec![[1, 2, 3, 255]; 4]);
        assert_eq!(generate(base.clone(), 0, Settings::default()), vec![base]);
    }

    #[test]
    fn strategies_do_not_change_1_21_1_levels() {
        // 1.21.1 has no mipmap strategies: a cutout setting on an opaque
        // image gives the same levels as the default.
        let base = image(
            2,
            vec![
                [0, 10, 20, 255],
                [0, 10, 20, 255],
                [0, 10, 20, 255],
                [255, 10, 20, 255],
            ],
        );
        let cutout = generate(
            base.clone(),
            1,
            Settings {
                strategy: Strategy::Cutout,
                has_transparent: true,
                ..Settings::default()
            },
        );
        assert_eq!(cutout, generate(base, 1, Settings::default()));
    }
}
