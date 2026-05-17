use std::fs;

use rand::{RngExt, distr::{Uniform}};
use rand_distr::Normal;
use crate::{
    structs::{Interval, Point, RGB, Ray, Vector},
    traits::Hittable,
};

pub struct Camera {
    // pub attributes
    pub aspect_ratio: f64,
    pub image_width: usize,

    // private attributes
    image_height: usize,
    real_aspect_ratio: f64,

    // camera settings
    position: Point,

    // viewport settings
    viewport_width: f64,
    viewport_height: f64,
    focal_distance: f64,
    viewport_position: Point,

    // deltas
    viewport_horizontal: Vector,
    viewport_vertical: Vector,
    pixel_to_viewport_horizontal_delta: Vector,
    pixel_to_viewport_vertical_delta: Vector,

    viewport_upper_left: Point,
    pixel_upper_left: Point,
    samples_per_pixel: usize,
}

impl Camera {
    pub fn from(aspect_ratio: f64, image_width: usize) -> Self {
        let mut s = Self {
            aspect_ratio,
            image_width,
            image_height: 0,
            real_aspect_ratio: 0.0,
            position: Point(0.0, 0.0, 0.0),
            viewport_width: 0.0,
            viewport_height: 0.0,
            focal_distance: 0.0,
            viewport_position: Point(0.0, 0.0, 0.0),
            viewport_horizontal: Vector(0.0, 0.0, 0.0),
            viewport_vertical: Vector(0.0, 0.0, 0.0),
            pixel_to_viewport_horizontal_delta: Vector(0.0, 0.0, 0.0),
            pixel_to_viewport_vertical_delta: Vector(0.0, 0.0, 0.0),
            viewport_upper_left: Point(0.0, 0.0, 0.0),
            pixel_upper_left: Point(0.0, 0.0, 0.0),
            samples_per_pixel: 9
        };
        s.initialize();
        s
    }

    pub fn render(&mut self, world: &Vec<&dyn Hittable>) {
        // self.initialize();

        let mut buffer = vec![];
        buffer.extend_from_slice(b"P6\n");
        buffer
            .extend_from_slice(format!("{} {}\n", self.image_width, self.image_height).as_bytes());
        buffer.extend_from_slice(b"255\n");

        for j in 0..self.image_height {
            for i in 0..self.image_width {
                let pixel_center = self.pixel_upper_left
                    + (i as f64 * self.pixel_to_viewport_horizontal_delta)
                    + (j as f64 * self.pixel_to_viewport_vertical_delta);
                // println!("pixel center: {pixel_center:?}");
                let ray_direction = self.position.vector_to(pixel_center);
                let ray = Ray {
                    origin: self.position,
                    direction: ray_direction,
                };

                let mut r = 0.0;
                let mut g = 0.0;
                let mut b = 0.0;
                let mut rng = rand::rng();
                // let distribution = Uniform::new(-0.5, 0.5).unwrap();
                let distribution = Normal::new(0.0, 0.25).unwrap();
                for _ in 0..self.samples_per_pixel {
                    let x_delta = rng.sample(distribution);
                    let y_delta = rng.sample(distribution);
                    // println!("{}, {}", x_delta, y_delta);
                    let local_ray_direction = ray_direction + x_delta * self.pixel_to_viewport_horizontal_delta + y_delta * self.pixel_to_viewport_vertical_delta;
                    let ray_color = self.ray_color(&Ray { origin: ray.origin, direction: local_ray_direction }, &world);
                    r += ray_color.0 as f64;
                    g += ray_color.1 as f64;
                    b += ray_color.2 as f64;
                }

                // let ray_color = self.ray_color(&ray, &world);

                // write color
                buffer.push((r / self.samples_per_pixel as f64) as u8);
                buffer.push((g / self.samples_per_pixel as f64) as u8);
                buffer.push((b / self.samples_per_pixel as f64) as u8);
            }
        }

        let _ = fs::write("test.ppm", buffer);
    }
    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64 / self.aspect_ratio) as usize;
        self.real_aspect_ratio = (self.image_width as f64) / self.image_height as f64;

        self.position = Point(0.0, 0.0, 0.0);
        self.focal_distance = 1.0;
        self.viewport_position = self.position + Vector(0.0, 0.0, -self.focal_distance);
        self.viewport_width = 2.0;
        self.viewport_height = self.viewport_width / self.real_aspect_ratio;

        // deltas
        self.viewport_horizontal = Vector(self.viewport_width, 0.0, 0.0);
        self.viewport_vertical = Vector(0.0, -self.viewport_height, 0.0);
        self.pixel_to_viewport_horizontal_delta =
            self.viewport_horizontal / self.image_width as f64;
        self.pixel_to_viewport_vertical_delta = self.viewport_vertical / self.image_height as f64;

        // start points
        self.viewport_upper_left =
            self.viewport_position - self.viewport_horizontal / 2.0 - self.viewport_vertical / 2.0;
        self.pixel_upper_left = self.viewport_upper_left
            + 0.5
                * (self.pixel_to_viewport_horizontal_delta + self.pixel_to_viewport_vertical_delta);
    }
    fn ray_color(&self, ray: &Ray, world: &Vec<&dyn Hittable>) -> RGB {
        let mut t = 20.0;
        let mut ray_hit = false;
        let mut normal = Vector(0.0, 0.0, 0.0);
        for &obj in world {
            let hit = obj.find_first_hit(&ray, Interval(0.0, t));
            if let Some(h) = hit
                && h.t < t
            {
                t = h.t;
                ray_hit = true;
                normal = h.normal;
            }
        }

        if ray_hit {
            // let n = ray.at(t).vector_from(ray.origin).unit_vector();
            let r = 0.5 * (normal.0 + 1.0) * 255.0;
            let g = 0.5 * (normal.1 + 1.0) * 255.0;
            let b = 0.5 * (normal.2 + 1.0) * 255.0;
            return RGB(r as u8, g as u8, b as u8);
            // return RGB(255, 0, 0);
        }

        // return RGB(0,0,0);

        let unit_direction = ray.direction.unit_vector();
        let alpha = 0.5 * (unit_direction.1 + 1.0);
        let beta = 1.0 - alpha;

        let r = (beta + alpha * 0.5) * 255.0;
        let g = (beta + alpha * 0.7) * 255.0;
        let b = (beta + alpha * 1.0) * 255.0;

        RGB(r as u8, g as u8, b as u8)
    }
}
