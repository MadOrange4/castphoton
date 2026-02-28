use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// A virtual camera with configurable position, orientation, field of view,
/// aspect ratio, and depth-of-field (aperture / focus distance).
pub struct Camera {
    origin: Point3,
    lower_left: Point3,
    horizontal: Vec3,
    vertical: Vec3,
    u: Vec3,
    v: Vec3,
    lens_radius: f64,
}

impl Camera {
    /// Create a new camera.
    ///
    /// - `look_from` — camera position
    /// - `look_at` — target point
    /// - `vup` — world "up" direction
    /// - `vfov` — vertical field of view in degrees
    /// - `aspect_ratio` — width / height
    /// - `aperture` — lens diameter (0 = pinhole, no DOF)
    /// - `focus_dist` — distance to the focus plane
    pub fn new(
        look_from: Point3,
        look_at: Point3,
        vup: Vec3,
        vfov: f64,
        aspect_ratio: f64,
        aperture: f64,
        focus_dist: f64,
    ) -> Self {
        let theta = vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        let w = (look_from - look_at).normalize();
        let u = vup.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = u * viewport_width * focus_dist;
        let vertical = v * viewport_height * focus_dist;
        let lower_left = look_from - horizontal / 2.0 - vertical / 2.0 - w * focus_dist;

        Self {
            origin: look_from,
            lower_left,
            horizontal,
            vertical,
            u,
            v,
            lens_radius: aperture / 2.0,
        }
    }

    /// Generate a ray through pixel coordinates (s, t) in [0, 1] range.
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = Vec3::random_in_unit_disk() * self.lens_radius;
        let offset = self.u * rd.x + self.v * rd.y;

        let direction =
            self.lower_left + self.horizontal * s + self.vertical * t - self.origin - offset;

        Ray::new(self.origin + offset, direction.normalize())
    }
}
