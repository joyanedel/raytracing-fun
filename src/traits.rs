use crate::structs::{HitRecord, Ray};

pub trait Hittable {
    fn find_first_hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}