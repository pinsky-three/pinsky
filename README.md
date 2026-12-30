# Pinsky · Wave Function Collapse

I grew the Pinsky logo from 32 × 32 to 256 × 256 pixels. Every 3 × 3 square in the result appears in the logo. Switch to a 4 × 4 window and **178 new patterns** appear.

![The Pinsky logo, the generated image and a magnified 4 × 4 pattern with three white pixels and one green pixel on black.](docs/patterns.png)

The square on the right appears **67 times** in the [generated image](output_v2.png). You won't find it anywhere in the [original logo](images/pinsky_tile_v2_32x32.png).

## How the pieces fit

The [Rust program](src/main.rs) slides a 3 × 3 window across the logo, one pixel at a time. That gives it 900 positions and just 50 distinct patterns. It uses each pattern exactly as it appears, without wrapping around edges, rotating or flipping.

Overlapping Wave Function Collapse starts with many possible patterns at each position. Each time it picks one, the neighboring choices narrow. A pattern one step to the right has to agree on two columns of pixels. A pattern one step down has to agree on two rows.

A 4 × 4 square contains four overlapping 3 × 3 squares. Each can come from a different part of the logo. For the highlighted square at **(209, 107)**, here’s where you can find each piece in the logo.

| Top left | Top right | Bottom left | Bottom right |
| --- | --- | --- | --- |
| (6, 14) | (13, 20) | (4, 9) | (5, 9) |

Coordinates give the top-left pixel of each square as `(x, y)`, counting from `(0, 0)` at the top left of each image.

## What changed at 4 × 4?

The output is eight times as wide and eight times as tall as the logo, giving it **64 times as many pixels**. A 3 × 3 window fits in 254 positions along each axis, so there are 254 × 254 = 64,516 windows to check.

| Window | Output positions | Distinct in logo | Distinct in output | New patterns | Positions with a new pattern |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3 × 3 | 64,516 | 50 | 50 | **0** | 0 |
| 4 × 4 | 64,009 | 117 | 295 | **178** | 5,043 |

A pattern counts as new if no window in the logo matches all its pixels in the same order, including alpha. Repeated occurrences count once in the “New patterns” column. The last column counts every occurrence, including overlaps.

## Check the result

You'll need [Rust and Cargo](https://rust-lang.org/tools/install/) and a C compiler for the underlying solver. Run these commands in a terminal.

```sh
git clone https://github.com/pinsky-three/pinsky.git
cd pinsky
cargo run --locked --example verify
```

The [checker](examples/verify.rs) reads the two saved PNGs and verifies the table and the 67 occurrences of the highlighted pattern. It exits with an error if the counts differ. The other PNGs in the repository root are earlier experiments.

## Generate another image

```sh
cargo run --release --locked
cargo run --locked --example verify -- generated.png
```

Each run writes to `generated.png`, replacing the previous run and leaving `output_v2.png` intact. The solver uses a time-based seed. The repository contains the original output but no saved seed, so use the saved image to reproduce the exact counts above. On fresh runs, the checker enforces the 3 × 3 rule and reports the new 4 × 4 counts.

## Credits

Based on Maxim Gumin’s [WaveFunctionCollapse](https://github.com/mxgmn/WaveFunctionCollapse). The generator uses [wfc-rs](https://github.com/nsmryan/wfc-rs), Rust bindings for [krychu/wfc](https://github.com/krychu/wfc).

## License

The code is available under the [MIT License](LICENSE).

**Pinsky logo and artwork © 2024–2026 Bregy Malpartida. All rights reserved.**
The MIT License excludes all visual assets in this repository, including the
[logo tiles](images/), the output PNGs in the repository root and the
[illustration](docs/patterns.png). Please ask for permission before reusing them.
