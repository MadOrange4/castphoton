<div align="center">

# castphoton

**A high-performance photorealistic ray tracer written in Rust**

Built with path tracing, BVH acceleration, and multi-threaded rendering via Rayon

[![CI](https://github.com/MadOrange4/castphoton/actions/workflows/ci.yml/badge.svg)](https://github.com/MadOrange4/castphoton/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](https://www.rust-lang.org/)

</div>

---

## What It Does

castphoton reads a TOML scene description and produces a photorealistic PNG image using Monte Carlo path tracing. Every pixel is computed by shooting hundreds of random rays into the scene, simulating how real light bounces off surfaces — diffuse, metallic, glass, and emissive materials all interact with physically accurate lighting.

### Features

- **Path tracing** with configurable samples-per-pixel and max bounce depth
- **Materials** — Lambertian (diffuse), Metal (reflective, configurable fuzz), Dielectric (glass/water with Schlick's approximation), Emissive (light sources)
- **Textures** — Solid color, checkerboard, gradient
- **Geometry** — Spheres, infinite planes
- **BVH acceleration** — Bounding Volume Hierarchy tree for O(log n) ray-object intersection
- **Depth of field** — Configurable aperture and focus distance for realistic camera blur
- **Multi-threaded** — Rayon-powered parallel rendering across all CPU cores
- **Progress bar** — Live terminal progress with ETA via indicatif
- **TOML scenes** — Human-readable scene files, no code changes needed
- **CLI overrides** — Change resolution, samples, depth from the command line

## Architecture

```
rays from camera
       │
       ▼
┌──────────────┐     ┌─────────────────┐     ┌──────────────┐
│   Camera     │────▶│   BVH Traverse  │────▶│   Material   │
│  (DOF lens)  │     │  (AABB + nodes) │     │   Scatter    │
└──────────────┘     └─────────────────┘     └──────┬───────┘
                                                    │
                                             reflected/refracted ray
                                                    │
                                                    ▼
                                              recurse (up to max_depth)
                                                    │
                                                    ▼
                                            accumulate color
                                                    │
                                                    ▼
                                          gamma correct → PNG pixel
```

## Quick Start

### Build

```bash
git clone https://github.com/MadOrange4/castphoton.git
cd castphoton
cargo build --release
```

### Render a scene

```bash
# Minimal scene (fast, ~2 seconds)
./target/release/castphoton scenes/minimal.toml -o minimal.png

# Showcase scene (glass + metal + emissive, ~30 seconds)
./target/release/castphoton scenes/showcase.toml -o showcase.png

# Cornell box (emissive lighting, ~60 seconds)
./target/release/castphoton scenes/cornell_box.toml -o cornell.png
```

### CLI options

```
Usage: castphoton [OPTIONS] <SCENE>

Arguments:
  <SCENE>  Path to a TOML scene file

Options:
  -o, --output <OUTPUT>    Output image path [default: output.png]
      --width <WIDTH>      Override image width
      --height <HEIGHT>    Override image height
  -s, --samples <SAMPLES>  Override samples per pixel
  -d, --depth <DEPTH>      Override max ray bounce depth
  -h, --help               Print help
  -V, --version            Print version
```

## Scene Format

Scenes are defined in TOML. Every scene has a `[camera]` and optionally `[render]`, `[background]`, `[[spheres]]`, and `[[planes]]`.

### Example

```toml
[render]
width   = 800
height  = 600
samples = 100

[camera]
look_from  = [3.0, 2.0, 6.0]
look_at    = [0.0, 0.5, 0.0]
vfov       = 30.0
aperture   = 0.05
focus_dist = 7.0

[background]
top    = [0.5, 0.7, 1.0]
bottom = [1.0, 1.0, 1.0]

[[planes]]
point  = [0.0, 0.0, 0.0]
normal = [0.0, 1.0, 0.0]
[planes.material]
type = "lambertian"
[planes.material.texture]
type  = "checker"
even  = [0.9, 0.9, 0.9]
odd   = [0.2, 0.2, 0.2]
scale = 10.0

[[spheres]]
center = [0.0, 1.0, 0.0]
radius = 1.0
[spheres.material]
type = "dielectric"
ior  = 1.5
```

### Materials

| Type | Properties | Description |
|------|-----------|-------------|
| `lambertian` | `texture` | Diffuse scattering (matte) |
| `metal` | `texture`, `fuzz` (0.0–1.0) | Specular reflection |
| `dielectric` | `ior` | Refraction + reflection (glass, water, diamond) |
| `emissive` | `color`, `intensity` | Light-emitting surface |

### Textures

| Type | Properties | Description |
|------|-----------|-------------|
| `solid` | `color` [r, g, b] | Single solid color |
| `checker` | `even`, `odd`, `scale` | 3D checkerboard pattern |
| `gradient` | `top`, `bottom` | Vertical gradient blend |

### Common IOR Values

| Material | Index of Refraction |
|----------|-------------------|
| Air | 1.0 |
| Water | 1.33 |
| Glass | 1.5 |
| Diamond | 2.42 |

## Project Structure

```
castphoton/
├── Cargo.toml
├── scenes/
│   ├── showcase.toml       # Flagship demo scene
│   ├── cornell_box.toml    # Classic Cornell Box
│   └── minimal.toml        # Quick test (low samples)
└── src/
    ├── main.rs             # CLI entry point (clap)
    ├── lib.rs              # Module declarations
    ├── vec3.rs             # Vec3/Point3/Color + math ops
    ├── ray.rs              # Ray type
    ├── camera.rs           # Camera with depth of field
    ├── hit.rs              # Hittable trait + HittableList
    ├── sphere.rs           # Sphere intersection
    ├── plane.rs            # Infinite plane intersection
    ├── aabb.rs             # Axis-Aligned Bounding Box
    ├── bvh.rs              # BVH tree (acceleration)
    ├── material.rs         # Lambertian, Metal, Dielectric, Emissive
    ├── texture.rs          # Solid, Checker, Gradient
    ├── scene.rs            # Scene (world + camera + background)
    ├── renderer.rs         # Multi-threaded path tracer
    └── config.rs           # TOML scene loader
```

## How It Works

1. **Camera** shoots primary rays through each pixel with jitter for anti-aliasing
2. **BVH traversal** finds the closest surface intersection in O(log n)
3. **Material scatter** determines reflected/refracted ray direction + color attenuation
4. **Recursive bounce** — the scattered ray becomes a new primary ray (up to `max_depth`)
5. **Monte Carlo integration** — averaging many random samples per pixel produces smooth, noise-free images
6. **Gamma correction** — linear light values are sqrt-mapped to sRGB for display

## Performance

| Scene | Resolution | Samples | Threads | Time |
|-------|-----------|---------|---------|------|
| minimal.toml | 400x225 | 10 | 8 | ~1s |
| showcase.toml | 1200x800 | 200 | 8 | ~30s |
| cornell_box.toml | 600x600 | 300 | 8 | ~45s |

*Benchmarked on Apple M1 Pro. Release build (`--release` flag is critical).*

Tips for faster renders:
- Always use `cargo build --release` — debug builds are 10–50x slower
- Lower `samples` for quick previews, increase for final quality
- Reduce `max_depth` for scenes without glass (8–10 is usually enough)

## License

MIT
