use crate::{
    structs::{HitRecord, Point},
    traits::Hittable,
};

pub(crate) struct Circle {
    pub radius: f64,
    pub center: Point,
}

impl Hittable for Circle {
    fn find_first_hit(
        &self,
        ray: &crate::structs::Ray,
        t_min: f64,
        t_max: f64,
    ) -> Option<crate::structs::HitRecord> {
        let oc = ray.origin.vector_to(self.center);
        let a = ray.direction.inner_dot_product();
        let h = ray.direction.dot_product(&oc);
        let c = oc.inner_dot_product() - self.radius.powi(2);

        let discriminant = h.powi(2) - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_discriminant = discriminant.sqrt();
        let root = (h - sqrt_discriminant) / a;
        if root <= t_min || t_max <= root  {
            let root = (h + sqrt_discriminant) / a;
            if (root <= t_min || t_max <= root) {
                return None;
            }
        }

        let r_location = ray.at(root);
        let outward_vector = r_location.vector_from(self.center) / self.radius;
        let mut record = HitRecord {
            t: root,
            point: r_location,
            normal: outward_vector,
            frontal_face: true
        };
        record.set_face_normal(&ray, &outward_vector);

        return Some(record);
    }
}
