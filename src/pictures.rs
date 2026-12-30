//! Pictures with all their smaller versions. The engine makes none for JPEG files,
//! and without them far surfaces glitter.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    TextureViewDescriptor, TextureViewDimension,
};

/// Side of the largest picture of a figure or a surface that goes to the graphics card. The web
/// page brings none larger: `tools/textures/small.py` makes them for it.
pub const SIDE: usize = if cfg!(target_arch = "wasm32") {
    512
} else {
    1024
};

/// The side of a picture that was halved until it is not larger than `most`.
pub fn halved(mut side: usize, most: usize) -> usize {
    while side > most {
        side /= 2;
    }
    side
}

/// Bytes of a picture of this side with all its smaller versions.
fn weight(side: usize) -> usize {
    (0..=side.ilog2())
        .map(|half| (side >> half).pow(2) * 4)
        .sum()
}

/// Appends all sizes of a square picture, from `top` down to one pixel.
pub fn shrink(image: &Image, srgb: bool, top: usize, out: &mut Vec<u8>) {
    let mut side = image.width() as usize;
    assert_eq!(image.height() as usize, side, "pictures are square");
    let pixels = image.data.as_ref().expect("pictures stay in memory");
    let decode: [f32; 256] = std::array::from_fn(|v| {
        let v = v as f32 / 255.0;
        if !srgb {
            v
        } else if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let encode: Vec<u8> = (0..4096)
        .map(|v| {
            let v = v as f32 / 4095.0;
            let v = if !srgb {
                v
            } else if v <= 0.003_130_8 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (v * 255.0 + 0.5) as u8
        })
        .collect();
    let mut level: Vec<[f32; 3]> = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            [
                decode[p[0] as usize],
                decode[p[1] as usize],
                decode[p[2] as usize],
            ]
        })
        .collect();
    loop {
        if side <= top {
            out.extend(level.iter().flat_map(|p| {
                let [r, g, b] = p.map(|v| encode[(v * 4095.0 + 0.5) as usize]);
                [r, g, b, 255]
            }));
        }
        if side == 1 {
            return;
        }
        let half = side / 2;
        level = (0..half * half)
            .map(|i| {
                let a = (i / half * side + i % half) * 2;
                std::array::from_fn(|c| {
                    (level[a][c] + level[a + 1][c] + level[a + side][c] + level[a + side + 1][c])
                        / 4.0
                })
            })
            .collect();
        side = half;
    }
}

/// A texture (or a stack of them) from the bytes `shrink` made.
pub fn texture(bytes: Vec<u8>, srgb: bool, side: usize, layers: Option<usize>) -> Image {
    assert_eq!(bytes.len(), weight(side) * layers.unwrap_or(1), "{side} px");
    let format = if srgb {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut image = Image::new_uninit(
        Extent3d {
            width: side as u32,
            height: side as u32,
            depth_or_array_layers: layers.unwrap_or(1) as u32,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(bytes);
    image.texture_descriptor = TextureDescriptor {
        label: Some("picture"),
        mip_level_count: side.ilog2() + 1,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        ..image.texture_descriptor
    };
    if layers.is_some() {
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..default()
        });
    }
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{CompressedImageFormats, ImageType};
    use std::path::{Path, PathBuf};

    fn plain(side: usize) -> Image {
        Image::new_fill(
            Extent3d {
                width: side as u32,
                height: side as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[90, 120, 150, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD,
        )
    }

    /// Every JPEG picture below a folder of `assets/`.
    fn pictures(folder: &Path, all: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                pictures(&path, all);
            } else if path.extension().is_some_and(|end| end == "jpg") {
                all.push(path);
            }
        }
    }

    /// Means of the fields of a board that is laid over a picture; those of colours as light.
    fn board(path: &Path) -> (usize, Vec<f32>) {
        const FIELDS: usize = 32;
        let name = path.file_stem().and_then(|name| name.to_str());
        let colours = name.is_some_and(|name| name.ends_with("_c") || name.ends_with("_a"));
        let bend = if colours { 2.2 } else { 1.0 };
        let light: [f32; 256] = std::array::from_fn(|v| (v as f32 / 255.0).powf(bend));
        let picture = Image::from_buffer(
            &std::fs::read(path).expect("a file"),
            ImageType::Extension("jpg"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD,
        );
        let picture = picture.expect("a picture");
        let side = picture.width() as usize;
        let field = side / FIELDS;
        let mut sums = vec![0.0; FIELDS * FIELDS * 3];
        let pixels = picture.data.expect("its pixels");
        for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (i % side, i / side);
            let at = (y / field * FIELDS + x / field) * 3;
            for (sum, value) in sums[at..].iter_mut().zip(&pixel[..3]) {
                *sum += light[usize::from(*value)] / (field * field) as f32;
            }
        }
        let numbers = sums.iter().map(|sum| 255.0 * sum.powf(1.0 / bend));
        (side, numbers.collect())
    }

    #[test]
    fn the_web_has_a_small_picture_of_every_large_one() {
        const WEB: usize = 512;
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let mut large = Vec::new();
        for folder in ["figures", "textures"] {
            pictures(&assets.join(folder), &mut large);
        }
        let mut small = Vec::new();
        pictures(&assets.join("small"), &mut small);
        let mut wrong = Vec::new();
        for path in large {
            let name = path.strip_prefix(&assets).expect("an asset");
            let (side, shows) = board(&path);
            if side <= WEB {
                continue;
            }
            let twin = assets.join("small").join(name);
            let Some(at) = small.iter().position(|own| *own == twin) else {
                wrong.push(format!("{} has none", name.display()));
                continue;
            };
            let (half, seen) = board(&small.swap_remove(at));
            let gaps = shows.iter().zip(&seen).map(|(a, b)| (a - b).abs());
            let gap = gaps.fold(0.0, f32::max);
            if half != halved(side, WEB) || gap > 8.0 {
                wrong.push(format!("{}: {half} px, {gap:.1} off", name.display()));
            }
        }
        wrong.extend(
            small
                .iter()
                .map(|own| format!("{} is alone", own.display())),
        );
        assert!(wrong.is_empty(), "run tools/textures/small.py: {wrong:#?}");
    }

    #[test]
    fn a_picture_of_any_side_can_be_made_smaller() {
        for (side, most, left) in [(96, 64, 48), (128, 64, 64), (96, 128, 96)] {
            assert_eq!(halved(side, most), left);
            let mut bytes = Vec::new();
            shrink(&plain(side), true, left, &mut bytes);
            let image = texture(bytes, true, left, None);
            assert_eq!(image.width() as usize, left);
        }
    }

    #[test]
    fn smaller_versions_keep_the_brightness() {
        // Black and white squares: half the light, not half the number.
        let side = 64;
        let pixels = (0..side * side)
            .flat_map(|i| {
                let v = if (i % side + i / side) % 2 == 0 {
                    0
                } else {
                    255
                };
                [v, v, v, 255]
            })
            .collect();
        let image = Image::new(
            Extent3d {
                width: side as u32,
                height: side as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD,
        );
        let mut out = Vec::new();
        shrink(&image, true, side / 2, &mut out);
        let texels: usize = (1..=side.ilog2()).map(|m| (side >> m) * (side >> m)).sum();
        assert_eq!(out.len(), texels * 4);
        assert_eq!(out[out.len() - 4], 188);
    }
}
