use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use clap::Parser;
use image::{ImageBuffer, Rgb};

use castphoton::config::load_scene;
use castphoton::renderer::Renderer;

/// castphoton — a high-performance photorealistic ray tracer
#[derive(Parser, Debug)]
#[command(name = "castphoton", version, about)]
struct Cli {
    /// Path to a TOML scene file
    scene: PathBuf,

    /// Output image path (PNG)
    #[arg(short, long, default_value = "output.png")]
    output: PathBuf,

    /// Override image width
    #[arg(long)]
    width: Option<u32>,

    /// Override image height
    #[arg(long)]
    height: Option<u32>,

    /// Override samples per pixel
    #[arg(short, long)]
    samples: Option<u32>,

    /// Override max ray bounce depth
    #[arg(short, long)]
    depth: Option<u32>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    println!();
    println!("  castphoton — path tracer");
    println!("  ========================");
    println!();
    println!("  Scene : {}", cli.scene.display());

    // Load scene from TOML.
    let (mut settings, scene) = load_scene(&cli.scene)?;

    // Apply CLI overrides.
    if let Some(w) = cli.width {
        settings.width = w;
    }
    if let Some(h) = cli.height {
        settings.height = h;
    }
    if let Some(s) = cli.samples {
        settings.samples_per_pixel = s;
    }
    if let Some(d) = cli.depth {
        settings.max_depth = d;
    }

    println!(
        "  Output: {} ({}x{}, {} spp, depth {})",
        cli.output.display(),
        settings.width,
        settings.height,
        settings.samples_per_pixel,
        settings.max_depth,
    );
    println!();

    // Render.
    let start = Instant::now();
    let renderer = Renderer::new(settings);
    let buffer = renderer.render(&scene);
    let elapsed = start.elapsed();

    // Ensure output directory exists.
    if let Some(parent) = cli.output.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    // Save to PNG.
    let w = renderer.settings.width;
    let h = renderer.settings.height;
    let img: ImageBuffer<Rgb<u8>, Vec<u8>> =
        ImageBuffer::from_raw(w, h, buffer).expect("Buffer size mismatch");
    img.save(&cli.output)?;

    println!();
    println!(
        "  Finished in {:.2}s — saved to {}",
        elapsed.as_secs_f64(),
        cli.output.display()
    );
    println!();

    Ok(())
}
