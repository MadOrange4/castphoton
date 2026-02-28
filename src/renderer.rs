use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;

use crate::ray::Ray;
use crate::scene::Scene;
use crate::vec3::Color;

/// Render settings.
pub struct RenderSettings {
    pub width: u32,
    pub height: u32,
    pub samples_per_pixel: u32,
    pub max_depth: u32,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            samples_per_pixel: 100,
            max_depth: 50,
        }
    }
}

/// Multi-threaded path-tracing renderer.
pub struct Renderer {
    pub settings: RenderSettings,
}

impl Renderer {
    pub fn new(settings: RenderSettings) -> Self {
        Self { settings }
    }

    /// Render the scene and return a buffer of RGB pixels (row-major, top to bottom).
    pub fn render(&self, scene: &Scene) -> Vec<u8> {
        let w = self.settings.width;
        let h = self.settings.height;
        let spp = self.settings.samples_per_pixel;

        let pb = ProgressBar::new(h as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template(
                    "  Rendering [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} scanlines ({eta})",
                )
                .unwrap()
                .progress_chars("##-"),
        );

        // Render all scanlines in parallel.
        let rows: Vec<Vec<[u8; 3]>> = (0..h)
            .into_par_iter()
            .rev()
            .map(|j| {
                let row: Vec<[u8; 3]> = (0..w)
                    .map(|i| {
                        let mut pixel_color = Color::zero();
                        for _ in 0..spp {
                            let u =
                                (i as f64 + rand::random::<f64>()) / (w as f64 - 1.0);
                            let v =
                                (j as f64 + rand::random::<f64>()) / (h as f64 - 1.0);
                            let ray = scene.camera.get_ray(u, v);
                            pixel_color += ray_color(
                                &ray,
                                scene,
                                self.settings.max_depth,
                            );
                        }
                        pixel_color.to_rgb(spp)
                    })
                    .collect();
                pb.inc(1);
                row
            })
            .collect();

        pb.finish_with_message("Done");

        // Flatten rows into a contiguous byte buffer.
        let mut buffer = Vec::with_capacity((w * h * 3) as usize);
        for row in rows {
            for pixel in row {
                buffer.extend_from_slice(&pixel);
            }
        }
        buffer
    }
}

/// Recursive path tracer: traces a ray into the scene, bouncing off surfaces.
fn ray_color(ray: &Ray, scene: &Scene, depth: u32) -> Color {
    if depth == 0 {
        return Color::zero();
    }

    // Check for intersection (t_min = 0.001 to avoid shadow acne).
    if let Some(rec) = scene.world.hit(ray, 0.001, f64::INFINITY) {
        let emitted = rec.material.emitted(rec.u, rec.v);

        if let Some(scatter) = rec.material.scatter(ray, &rec) {
            return emitted
                + scatter.attenuation * ray_color(&scatter.scattered, scene, depth - 1);
        }

        return emitted;
    }

    // No hit — return background gradient.
    scene.background(ray)
}
