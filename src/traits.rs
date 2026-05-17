use crate::structs::{HitRecord, Interval, Ray};

pub trait Hittable {
    fn find_first_hit(&self, ray: &Ray, interval: Interval) -> Option<HitRecord>;
}