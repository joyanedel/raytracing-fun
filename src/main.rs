use std::fs;

use crate::{camera::Camera, objects::sphere::Circle, structs::{Interval, Point, RGB, Ray, Vector}, traits::Hittable};

mod structs;
mod traits;
mod objects;
mod camera;

fn main() {
    let mut camera = Camera::from(16.0 / 9.0,400);

    let scenario: Vec<&dyn Hittable> = vec![
        &Circle { radius: 0.5, center: Point(0.0, 0.0, -2.0)},
        &Circle { radius: 0.5, center: Point(1.0, 0.0, -3.0)},
        &Circle {radius: 100.0, center: Point(0.0, -100.5, -1.0)},
        &Circle {radius: 0.5, center: Point(-1.0, 0.0, -1.0)}
    ];
    
    camera.render(&scenario);

}