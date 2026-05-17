use std::fs;

use crate::{objects::sphere::Circle, structs::{Point, RGB, Ray, Vector}, traits::Hittable};

mod structs;
mod traits;
mod objects;

fn main() {
    // rendered image settings
    let ideal_aspect_ratio = 16.0 / 9.0; // 16 / 9 [width/height]
    let image_width = 400usize;
    let image_height = (image_width as f64 / ideal_aspect_ratio) as usize;
    let real_aspect_ratio = (image_width as f64) / (image_height as f64);

    // viewport settings
    let focal_distance = 1.0;
    let viewport_width = 2.0;
    let viewport_height = viewport_width / real_aspect_ratio;
    let viewport_position = Point(0.0, 0.0, -focal_distance); // x to right, y to up, z to screen direction outside so -z is inside the monitor / screen
    
    // renders and camera
    let camera_position = Point(0.0, 0.0, 0.0);

    // delta vectors
    let viewport_horizontal = Vector(viewport_width, 0.0, 0.0);
    let viewport_vertical = Vector(0.0, -viewport_height, 0.0); // to -y due to image pixels being inverted respect to real coordinates, the lower the screen pixel, the greater the y pixel coordinate
    let pixel_to_viewport_horizontal_delta = viewport_horizontal / (image_width as f64);
    let pixel_to_viewport_vertical_delta = viewport_vertical / (image_height as f64);

    // wrap up
    let viewport_upper_left = camera_position + viewport_position.as_vector() - 0.5 * (
        viewport_horizontal + viewport_vertical
    );
    let pixel_upper_left = viewport_upper_left + pixel_to_viewport_horizontal_delta / 2.0 + pixel_to_viewport_vertical_delta / 2.0;

    // println!("p_w: {:?}, p_h: {:?}", pixel_to_viewport_horizontal_delta, pixel_to_viewport_vertical_delta);
    // println!("viwport 00: {:?}", viewport_upper_left);
    println!("pixel 00: {pixel_upper_left:?}");

    // let pixels = vec![vec![(255u8, 122u8, 200u8); image_width]; image_height];

    // let scenario = vec![
    //     // Circle {radius: 1.5, center: Point(-1.0, 1.0, -3.0)}
    //     // Circle {radius: 100.0, center: Point(0.0, -100.5, -1.0)}
    //     // Circle {radius: 1.0, center: Point(-3.0, -2.0, -5.0)}
    //     Circle {radius: 0.5, center: Point(-1.0, 0.0, -1.0)}
    // ];
    let scenario: Vec<&dyn Hittable> = vec![
        &Circle { radius: 0.5, center: Point(0.0, 0.0, -2.0)},
        &Circle { radius: 0.5, center: Point(1.0, 0.0, -3.0)},
        &Circle {radius: 100.0, center: Point(0.0, -100.5, -1.0)},
        &Circle {radius: 0.5, center: Point(-1.0, 0.0, -1.0)}
    ];


    let mut buffer = vec![];
    buffer.extend_from_slice(b"P6\n");
    buffer.extend_from_slice(format!("{image_width} {image_height}\n").as_bytes());
    buffer.extend_from_slice(b"255\n");

    for j in 0..image_height {
        for i in 0..image_width {
            let pixel_center = pixel_upper_left + (i as f64 * pixel_to_viewport_horizontal_delta) + (j as f64 * pixel_to_viewport_vertical_delta);
            // println!("pixel center: {pixel_center:?}");
            let ray_direction = camera_position.vector_to(pixel_center);
            let ray = Ray {origin: camera_position, direction: ray_direction};

            let ray_color = get_ray_color(&ray, &scenario);
            // buffer.extend_from_slice(&vec![ray_color.0, ray_color.1, ray_color.2]);
            buffer.push(ray_color.0);
            buffer.push(ray_color.1);
            buffer.push(ray_color.2);
        }
    }

    fs::write("test.ppm", buffer);

    // write_pixels(pixels);
}

fn get_ray_color(ray: &Ray, scenario: &Vec<&dyn Hittable>) -> RGB {
    // let t = hit_circle(&ray, &scenario[0]);
    let mut t = 20.0;
    let mut ray_hit = false;
    let mut normal = Vector(0.0, 0.0, 0.0);
    for &obj in scenario {
        let hit = obj.find_first_hit(&ray, 0.0, t);
        if let Some(h) = hit && h.t < t {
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

fn hit_circle(ray: &Ray, circle: &Circle) -> f64 {
    let oc = ray.origin.vector_to(circle.center);
    let a = ray.direction.inner_dot_product();
    let h = ray.direction.dot_product(&oc);
    let c = oc.inner_dot_product() - circle.radius.powi(2);

    let discriminant = h.powi(2) - a*c;
    if discriminant >= 0.0 {
        (h - discriminant.sqrt()) / a
    } else {
        -1.0
    }
}

fn write_pixels(pixels: Vec<Vec<(u8, u8, u8)>>) {
    let mut buffer = vec![];
    let height = pixels.len();
    let width = pixels[0].len();

    // ppm headers
    buffer.extend_from_slice(b"P6\n");
    buffer.extend_from_slice(format!("{width} {height}\n").as_bytes());
    buffer.extend_from_slice(b"255\n");

    for i in 0..width {
        for j in 0..height {
            buffer.push(pixels[j][i].0);
            buffer.push(pixels[j][i].1);
            buffer.push(pixels[j][i].2);
        }
    }

    fs::write("test.ppm", buffer);
}
