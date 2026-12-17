//! Embeds the cat logo in the exe, so File Explorer shows it.

use std::path::Path;
use std::{env, fs, io};

#[path = "src/icon.rs"]
mod icon;

/// Explorer picks the closest size for each view.
const SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/icon.rs");

    let out_dir = env::var("OUT_DIR").map_err(io::Error::other)?;
    let path = Path::new(&out_dir).join("scratchy.ico");
    fs::write(&path, ico_file())?;

    winresource::WindowsResource::new()
        .set_icon(&path.to_string_lossy())
        .set("ProductName", "Scratchy")
        .set("FileDescription", "Scratchy")
        .compile()
}

/// An .ico file: a header, a directory with one entry per size, then the images.
fn ico_file() -> Vec<u8> {
    let images = SIZES.map(|size| (size, ico_image(size)));

    let mut file = Vec::new();
    file.extend(0_u16.to_le_bytes()); // Reserved.
    file.extend(1_u16.to_le_bytes()); // Type: icon.
    file.extend((images.len() as u16).to_le_bytes());

    let mut offset = 6 + 16 * images.len();
    for (size, image) in &images {
        let side = u8::try_from(*size).unwrap_or(0); // 0 means 256.
        file.extend([side, side, 0, 0]); // Width, height, no palette, reserved.
        file.extend(1_u16.to_le_bytes()); // Color planes.
        file.extend(32_u16.to_le_bytes()); // Bits per pixel.
        file.extend((image.len() as u32).to_le_bytes());
        file.extend((offset as u32).to_le_bytes());
        offset += image.len();
    }
    for (_, image) in &images {
        file.extend(image);
    }
    file
}

/// One image: a bitmap header, BGRA rows from bottom to top, then a 1-bit mask.
fn ico_image(size: u32) -> Vec<u8> {
    let mut image = Vec::new();
    image.extend(40_u32.to_le_bytes()); // Header size.
    image.extend(size.to_le_bytes());
    image.extend((size * 2).to_le_bytes()); // Height counts the mask too.
    image.extend(1_u16.to_le_bytes()); // Color planes.
    image.extend(32_u16.to_le_bytes()); // Bits per pixel.
    image.extend([0; 24]); // Uncompressed, defaults for the rest.

    let pixels = icon::rgba(size);
    for row in pixels.chunks_exact(size as usize * 4).rev() {
        for pixel in row.as_chunks::<4>().0 {
            image.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    // The alpha channel handles transparency, so the mask is all zeros.
    // Each mask row is padded to 4 bytes.
    let mask_row = size.div_ceil(32) * 4;
    image.resize(image.len() + (mask_row * size) as usize, 0);
    image
}
