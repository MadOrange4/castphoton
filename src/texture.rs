use crate::vec3::{Color, Point3};
use serde::Deserialize;

/// Texture types for surface coloring.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Texture {
    Solid {
        color: [f64; 3],
    },
    Checker {
        even: [f64; 3],
        odd: [f64; 3],
        #[serde(default = "default_scale")]
        scale: f64,
    },
    Gradient {
        top: [f64; 3],
        bottom: [f64; 3],
    },
}

fn default_scale() -> f64 {
    10.0
}

impl Default for Texture {
    fn default() -> Self {
        Texture::Solid {
            color: [0.8, 0.8, 0.8],
        }
    }
}

impl Texture {
    pub fn value(&self, _u: f64, v: f64, point: &Point3) -> Color {
        match self {
            Texture::Solid { color } => Color::new(color[0], color[1], color[2]),

            Texture::Checker { even, odd, scale } => {
                let sines = (scale * point.x).sin()
                    * (scale * point.y).sin()
                    * (scale * point.z).sin();
                if sines < 0.0 {
                    Color::new(odd[0], odd[1], odd[2])
                } else {
                    Color::new(even[0], even[1], even[2])
                }
            }

            Texture::Gradient { top, bottom } => {
                let t = v.clamp(0.0, 1.0);
                let top = Color::new(top[0], top[1], top[2]);
                let bottom = Color::new(bottom[0], bottom[1], bottom[2]);
                bottom * (1.0 - t) + top * t
            }
        }
    }

    /// Helper to create a solid color texture.
    pub fn solid(r: f64, g: f64, b: f64) -> Self {
        Texture::Solid { color: [r, g, b] }
    }

    pub fn color_from_arr(arr: &[f64; 3]) -> Color {
        Color::new(arr[0], arr[1], arr[2])
    }
}
