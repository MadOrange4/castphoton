use crate::aabb::{Aabb, Bounded};
use crate::hit::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::sphere::Sphere;

/// Bounding Volume Hierarchy node for O(log n) ray intersection.
pub enum BvhNode {
    Leaf {
        sphere: Sphere,
        bbox: Aabb,
    },
    Interior {
        left: Box<BvhNode>,
        right: Box<BvhNode>,
        bbox: Aabb,
    },
}

impl BvhNode {
    /// Build a BVH from a list of spheres.
    pub fn build(mut spheres: Vec<Sphere>) -> Self {
        if spheres.len() == 1 {
            let sphere = spheres.pop().unwrap();
            let bbox = sphere.bounding_box();
            return BvhNode::Leaf { sphere, bbox };
        }

        // Compute combined bounding box.
        let mut combined = Aabb::empty();
        for s in &spheres {
            combined = Aabb::surrounding(&combined, &s.bounding_box());
        }

        let axis = combined.longest_axis();

        // Sort along the longest axis.
        spheres.sort_by(|a, b| {
            a.center[axis]
                .partial_cmp(&b.center[axis])
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        if spheres.len() == 2 {
            let right_sphere = spheres.pop().unwrap();
            let left_sphere = spheres.pop().unwrap();
            let left_bbox = left_sphere.bounding_box();
            let right_bbox = right_sphere.bounding_box();
            let bbox = Aabb::surrounding(&left_bbox, &right_bbox);
            return BvhNode::Interior {
                left: Box::new(BvhNode::Leaf {
                    sphere: left_sphere,
                    bbox: left_bbox,
                }),
                right: Box::new(BvhNode::Leaf {
                    sphere: right_sphere,
                    bbox: right_bbox,
                }),
                bbox,
            };
        }

        let mid = spheres.len() / 2;
        let right_half: Vec<Sphere> = spheres.split_off(mid);
        let left_half = spheres;

        let left = Box::new(BvhNode::build(left_half));
        let right = Box::new(BvhNode::build(right_half));
        let bbox = Aabb::surrounding(&left.bounding_box(), &right.bounding_box());

        BvhNode::Interior { left, right, bbox }
    }

    fn bounding_box(&self) -> Aabb {
        match self {
            BvhNode::Leaf { bbox, .. } => *bbox,
            BvhNode::Interior { bbox, .. } => *bbox,
        }
    }
}

impl Hittable for BvhNode {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        match self {
            BvhNode::Leaf { sphere, bbox } => {
                if !bbox.hit(ray, t_min, t_max) {
                    return None;
                }
                sphere.hit(ray, t_min, t_max)
            }
            BvhNode::Interior {
                left, right, bbox, ..
            } => {
                if !bbox.hit(ray, t_min, t_max) {
                    return None;
                }
                let left_hit = left.hit(ray, t_min, t_max);
                let new_max = left_hit.as_ref().map_or(t_max, |h| h.t);
                let right_hit = right.hit(ray, t_min, new_max);
                right_hit.or(left_hit)
            }
        }
    }
}

unsafe impl Send for BvhNode {}
unsafe impl Sync for BvhNode {}
