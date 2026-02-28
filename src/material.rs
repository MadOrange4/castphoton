use rand::Rng;
use serde::Deserialize;

use crate::hit::HitRecord;
use crate::ray::Ray;
use crate::texture::Texture;
use crate::vec3::{Color, Vec3};

/// Material types that determine how light interacts with a surface.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Material {
    /// Diffuse (Lambertian) material — scatters light in random hemisphere directions.
    Lambertian {
        #[serde(default)]
        texture: Texture,
    },

    /// Metallic surface — reflects rays with optional fuzziness.
    Metal {
        #[serde(default)]
        texture: Texture,
        #[serde(default)]
        fuzz: f64,
    },

    /// Dielectric (glass) — refracts and reflects light based on index of refraction.
    Dielectric {
        /// Index of refraction (glass ≈ 1.5, water ≈ 1.33, diamond ≈ 2.42).
        #[serde(default = "default_ior")]
        ior: f64,
    },

    /// Emissive surface — emits light of a given color and intensity.
    Emissive {
        color: [f64; 3],
        #[serde(default = "default_intensity")]
        intensity: f64,
    },
}

fn default_ior() -> f64 {
    1.5
}
fn default_intensity() -> f64 {
    1.0
}

impl Default for Material {
    fn default() -> Self {
        Material::Lambertian {
            texture: Texture::default(),
        }
    }
}

/// Result of a material scatter event.
pub struct ScatterResult {
    pub attenuation: Color,
    pub scattered: Ray,
}

impl Material {
    /// Scatter an incoming ray at a hit point. Returns `None` if absorbed.
    pub fn scatter(&self, ray: &Ray, rec: &HitRecord) -> Option<ScatterResult> {
        match self {
            Material::Lambertian { texture } => {
                let mut scatter_dir = rec.normal + Vec3::random_unit_vector();
                if scatter_dir.near_zero() {
                    scatter_dir = rec.normal;
                }
                Some(ScatterResult {
                    attenuation: texture.value(rec.u, rec.v, &rec.point),
                    scattered: Ray::new(rec.point, scatter_dir.normalize()),
                })
            }

            Material::Metal { texture, fuzz } => {
                let reflected = ray.direction.normalize().reflect(rec.normal);
                let scattered_dir =
                    reflected + Vec3::random_in_unit_sphere() * fuzz.clamp(0.0, 1.0);
                if scattered_dir.dot(rec.normal) > 0.0 {
                    Some(ScatterResult {
                        attenuation: texture.value(rec.u, rec.v, &rec.point),
                        scattered: Ray::new(rec.point, scattered_dir.normalize()),
                    })
                } else {
                    None
                }
            }

            Material::Dielectric { ior } => {
                let eta_ratio = if rec.front_face { 1.0 / ior } else { *ior };
                let unit_dir = ray.direction.normalize();

                let cos_theta = (-unit_dir).dot(rec.normal).min(1.0);
                let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

                let cannot_refract = eta_ratio * sin_theta > 1.0;
                let mut rng = rand::thread_rng();

                let direction = if cannot_refract
                    || schlick_reflectance(cos_theta, eta_ratio) > rng.gen::<f64>()
                {
                    unit_dir.reflect(rec.normal)
                } else {
                    unit_dir.refract(rec.normal, eta_ratio)
                };

                Some(ScatterResult {
                    attenuation: Color::new(1.0, 1.0, 1.0),
                    scattered: Ray::new(rec.point, direction.normalize()),
                })
            }

            Material::Emissive { .. } => None,
        }
    }

    /// Returns emitted light color. Only emissive materials emit.
    pub fn emitted(&self, _u: f64, _v: f64) -> Color {
        match self {
            Material::Emissive { color, intensity } => {
                Color::new(color[0], color[1], color[2]) * *intensity
            }
            _ => Color::zero(),
        }
    }
}

/// Schlick's approximation for reflectance.
fn schlick_reflectance(cosine: f64, ior: f64) -> f64 {
    let r0 = ((1.0 - ior) / (1.0 + ior)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}
