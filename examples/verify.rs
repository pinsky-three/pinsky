//! Count overlapping windows directly from the PNGs, independently of the solver.
use std::{collections::HashMap, env, error::Error};

use wfc_rs::WfcImage;

const LOGO: &str = "images/pinsky_tile_v2_32x32.png";
const REFERENCE: &str = "output_v2.png";

fn load(path: &str, size: i32) -> Result<Vec<u8>, String> {
    // wfc-rs 0.6.1 can return Some with a null image on a decoding error.
    let image = WfcImage::from_file(path)
        .filter(|image| !image.img.is_null())
        .ok_or_else(|| format!("Could not load {path}"))?;
    if (image.width(), image.height(), image.component_cnt()) != (size, size, 4) {
        return Err(format!("Expected a {size} × {size} RGBA image at {path}"));
    }
    Ok(image.vec())
}

fn patch(pixels: &[u8], width: usize, x: usize, y: usize, n: usize) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(n * n * 4);
    for row in y..y + n {
        let start = (row * width + x) * 4;
        bytes.extend_from_slice(&pixels[start..start + n * 4]);
    }
    bytes
}

fn counts(pixels: &[u8], side: usize, n: usize) -> HashMap<Vec<u8>, usize> {
    let mut counts = HashMap::new();
    for y in 0..=side - n {
        for x in 0..=side - n {
            *counts.entry(patch(pixels, side, x, y, n)).or_default() += 1;
        }
    }
    counts
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| REFERENCE.into());
    let logo = load(LOGO, 32)?;
    let output = load(&path, 256)?;
    println!("Comparing {path} with {LOGO}");

    for n in [3, 4] {
        let source = counts(&logo, 32, n);
        let mut result = counts(&output, 256, n);
        let windows = result.values().sum::<usize>();
        let distinct = result.len();
        result.retain(|pattern, _| !source.contains_key(pattern));
        let new = result.len();
        let occurrences = result.values().sum::<usize>();
        println!(
            "{n} × {n} | {windows} windows | {} distinct in logo | {distinct} distinct in output | \
             {new} new patterns at {occurrences} positions",
            source.len()
        );

        if n == 3 && new != 0 {
            return Err("Found a 3 × 3 pattern absent from the logo".into());
        }
        if path != REFERENCE {
            continue;
        }
        let expected = match n {
            3 => (64_516, 50, 50, 0, 0),
            _ => (64_009, 117, 295, 178, 5_043),
        };
        if (windows, source.len(), distinct, new, occurrences) != expected {
            return Err("Counts differ from the published result".into());
        }
        if n == 4 {
            let example = patch(&output, 256, 209, 107, n);
            if result.get(&example) != Some(&67) {
                return Err("Expected the new pattern at (209, 107) to occur 67 times".into());
            }
            println!(
                "The 4 × 4 pattern at (209, 107) is absent from the logo and occurs 67 times."
            );
        }
    }
    Ok(())
}
