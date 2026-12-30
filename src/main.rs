use std::error::Error;

use wfc_rs::{Wfc, WfcImage};

const INPUT: &str = "images/pinsky_tile_v2_32x32.png";
const OUTPUT: &str = "generated.png";

fn main() -> Result<(), Box<dyn Error>> {
    let image = WfcImage::from_file(INPUT)
        .filter(|image| !image.img.is_null())
        .ok_or_else(|| format!("Could not load {INPUT}. Run from the repository root."))?;

    // Use only patches inside the logo, without wrapping, flipping or rotating.
    let mut wfc = Wfc::overlapping(256, 256, image, 3, 3, false, false, false, false)
        .ok_or("Could not initialize Wave Function Collapse")?;
    wfc.run(None, None)?;
    wfc.export(OUTPUT)?;
    println!("Wrote {OUTPUT}");

    Ok(())
}
