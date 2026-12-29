//! Pictures with all their smaller versions. The engine makes none for JPEG files,
//! and without them far surfaces glitter.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    TextureViewDescriptor, TextureViewDimension,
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
