use crate::camera::Camera;
use crate::hit::Hittable;
use crate::ray::Ray;
use crate::vec3::Color;

/// A scene contains the world geometry and the camera.
pub struct Scene {
    pub world: Box<dyn Hittable>,
    pub camera: Camera,
    pub background_top: Color,
    pub background_bottom: Color,
}

impl Scene {
    pub fn new(
        world: Box<dyn Hittable>,
        camera: Camera,
        background_top: Color,
        background_bottom: Color,
    ) -> Self {
        Self {
            world,
            camera,
            background_top,
            background_bottom,
        }
    }

    /// Compute the background color for rays that miss all geometry.
    pub fn background(&self, ray: &Ray) -> Color {
        let unit_dir = ray.direction.normalize();
        let t = 0.5 * (unit_dir.y + 1.0);
        self.background_bottom * (1.0 - t) + self.background_top * t
    }
}
