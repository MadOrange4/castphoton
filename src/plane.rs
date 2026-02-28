use crate::hit::{HitRecord, Hittable};
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

/// An infinite plane defined by a point and a normal vector.
pub struct Plane {
    pub point: Point3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    pub fn new(point: Point3, normal: Vec3, material: Material) -> Self {
        Self {
            point,
            normal: normal.normalize(),
            material,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.direction);

        // Nearly parallel — no intersection.
        if denom.abs() < 1e-8 {
            return None;
        }

        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.at(t);

        // Compute UV from the hit point projected onto the plane.
        let d = point - self.point;
        // Build a tangent frame: pick an arbitrary axis not parallel to the normal.
        let tangent = if self.normal.x.abs() > 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u_axis = self.normal.cross(tangent).normalize();
        let v_axis = self.normal.cross(u_axis);

        let u = d.dot(u_axis) * 0.1; // scale UVs
        let v = d.dot(v_axis) * 0.1;

        let mut rec = HitRecord {
            point,
            normal: self.normal,
            t,
            front_face: true,
            material: self.material.clone(),
            u,
            v,
        };
        rec.set_face_normal(ray, self.normal);
        Some(rec)
    }
}
