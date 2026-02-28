use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::bvh::BvhNode;
use crate::camera::Camera;
use crate::hit::HittableList;
use crate::material::Material;
use crate::plane::Plane;
use crate::renderer::RenderSettings;
use crate::scene::Scene;
use crate::sphere::Sphere;
use crate::vec3::{Color, Point3, Vec3};

// ── TOML schema types ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct SceneFile {
    pub render: Option<RenderConfig>,
    pub camera: CameraConfig,
    pub background: Option<BackgroundConfig>,
    #[serde(default)]
    pub spheres: Vec<SphereConfig>,
    #[serde(default)]
    pub planes: Vec<PlaneConfig>,
}

#[derive(Debug, Deserialize)]
pub struct RenderConfig {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub samples: Option<u32>,
    pub max_depth: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct CameraConfig {
    pub look_from: [f64; 3],
    pub look_at: [f64; 3],
    #[serde(default = "default_vup")]
    pub vup: [f64; 3],
    #[serde(default = "default_vfov")]
    pub vfov: f64,
    #[serde(default)]
    pub aperture: f64,
    pub focus_dist: Option<f64>,
}

fn default_vup() -> [f64; 3] {
    [0.0, 1.0, 0.0]
}
fn default_vfov() -> f64 {
    40.0
}

#[derive(Debug, Deserialize)]
pub struct BackgroundConfig {
    #[serde(default = "default_bg_top")]
    pub top: [f64; 3],
    #[serde(default = "default_bg_bottom")]
    pub bottom: [f64; 3],
}

fn default_bg_top() -> [f64; 3] {
    [0.5, 0.7, 1.0]
}
fn default_bg_bottom() -> [f64; 3] {
    [1.0, 1.0, 1.0]
}

#[derive(Debug, Deserialize)]
pub struct SphereConfig {
    pub center: [f64; 3],
    pub radius: f64,
    pub material: Material,
}

#[derive(Debug, Deserialize)]
pub struct PlaneConfig {
    pub point: [f64; 3],
    pub normal: [f64; 3],
    pub material: Material,
}

// ── Loading ─────────────────────────────────────────────────────────────

/// Load a scene from a TOML file and return render settings + Scene.
pub fn load_scene(path: &Path) -> Result<(RenderSettings, Scene)> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read scene file: {}", path.display()))?;

    let scene_file: SceneFile =
        toml::from_str(&contents).with_context(|| "Failed to parse scene TOML")?;

    // Build render settings.
    let mut settings = RenderSettings::default();
    if let Some(ref r) = scene_file.render {
        if let Some(w) = r.width {
            settings.width = w;
        }
        if let Some(h) = r.height {
            settings.height = h;
        }
        if let Some(s) = r.samples {
            settings.samples_per_pixel = s;
        }
        if let Some(d) = r.max_depth {
            settings.max_depth = d;
        }
    }

    let aspect = settings.width as f64 / settings.height as f64;

    // Build camera.
    let cam_cfg = &scene_file.camera;
    let look_from = Point3::new(cam_cfg.look_from[0], cam_cfg.look_from[1], cam_cfg.look_from[2]);
    let look_at = Point3::new(cam_cfg.look_at[0], cam_cfg.look_at[1], cam_cfg.look_at[2]);
    let vup = Vec3::new(cam_cfg.vup[0], cam_cfg.vup[1], cam_cfg.vup[2]);
    let focus_dist = cam_cfg
        .focus_dist
        .unwrap_or_else(|| (look_from - look_at).length());

    let camera = Camera::new(
        look_from,
        look_at,
        vup,
        cam_cfg.vfov,
        aspect,
        cam_cfg.aperture,
        focus_dist,
    );

    // Background.
    let bg = scene_file.background.unwrap_or(BackgroundConfig {
        top: default_bg_top(),
        bottom: default_bg_bottom(),
    });
    let bg_top = Color::new(bg.top[0], bg.top[1], bg.top[2]);
    let bg_bottom = Color::new(bg.bottom[0], bg.bottom[1], bg.bottom[2]);

    // Build world objects.
    let mut flat_objects: HittableList = HittableList::new();

    // Planes go into the flat list (not BVH-friendly).
    for p in &scene_file.planes {
        flat_objects.add(Box::new(Plane::new(
            Point3::new(p.point[0], p.point[1], p.point[2]),
            Vec3::new(p.normal[0], p.normal[1], p.normal[2]),
            p.material.clone(),
        )));
    }

    // Spheres go into a BVH.
    let spheres: Vec<Sphere> = scene_file
        .spheres
        .iter()
        .map(|s| {
            Sphere::new(
                Point3::new(s.center[0], s.center[1], s.center[2]),
                s.radius,
                s.material.clone(),
            )
        })
        .collect();

    if !spheres.is_empty() {
        let bvh = BvhNode::build(spheres);
        flat_objects.add(Box::new(bvh));
    }

    let scene = Scene::new(Box::new(flat_objects), camera, bg_top, bg_bottom);

    Ok((settings, scene))
}
