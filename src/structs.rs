use core::f64;
use std::ops::{Add, Div, Mul, Sub};

use rand::RngExt;
use rand_distr::Uniform;

/// RGB struct to store values that represent a RGB triplet
///
/// Range: 0-255
pub struct RGB(
    /// Red value
    pub u8,
    /// Green value
    pub u8,
    /// Blue value
    pub u8,
);
#[derive(Clone, Copy, Debug)]
pub struct Point(pub f64, pub f64, pub f64);
#[derive(Clone, Copy, Debug)]
pub struct Vector(pub f64, pub f64, pub f64);
#[derive(Debug)]
pub struct Ray {
    pub origin: Point,
    pub direction: Vector,
}

pub struct HitRecord {
    pub point: Point,
    pub normal: Vector,
    pub t: f64,
    pub frontal_face: bool,
}

pub struct Interval(pub f64, pub f64);

// point operations
impl Point {
    pub fn as_vector(&self) -> Vector {
        Vector(self.0, self.1, self.2)
    }

    pub fn vector_from(&self, point: Self) -> Vector {
        self.as_vector() - point.as_vector()
    }

    pub fn vector_to(&self, point: Self) -> Vector {
        point.as_vector() - self.as_vector()
    }
}

impl Add<Vector> for Point {
    type Output = Self;
    fn add(self, rhs: Vector) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }
}

impl Sub<Vector> for Point {
    type Output = Self;
    fn sub(self, rhs: Vector) -> Self::Output {
        self + (rhs * -1.0)
    }
}

// vector operations
impl Vector {
    pub fn dot_product(&self, rhs: &Self) -> f64 {
        (self.0 * rhs.0) + (self.1 * rhs.1) + (self.2 * rhs.2)
    }

    pub fn inner_dot_product(&self) -> f64 {
        self.dot_product(&self)
    }

    pub fn norm(&self) -> f64 {
        f64::sqrt(self.inner_dot_product())
    }

    pub fn unit_vector(&self) -> Self {
        *self / self.norm()
    }

    pub fn random_unit_vector() -> Self {
        let mut rng = rand::rng();
        let theta = rng.sample(Uniform::new_inclusive(0.0, 2.0 * f64::consts::PI).unwrap());
        let phi = rng.sample(Uniform::new_inclusive(0.0, f64::consts::PI).unwrap());

        let x = 1.0 * f64::sin(theta) * f64::cos(phi);
        let y = 1.0 * f64::sin(theta) * f64::sin(phi);
        let z = 1.0 * f64::cos(theta);

        Self(x, y, z)
    }
}

impl Add for Vector {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }
}

impl Sub for Vector {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        self + (rhs * -1.0)
    }
}

impl Mul for Vector {
    type Output = f64;
    fn mul(self, rhs: Self) -> Self::Output {
        self.dot_product(&rhs)
    }
}

impl Mul<f64> for Vector {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self::Output {
        Self(self.0 * rhs, self.1 * rhs, self.2 * rhs)
    }
}
impl Mul<Vector> for f64 {
    type Output = Vector;
    fn mul(self, rhs: Vector) -> Self::Output {
        rhs * self
    }
}

impl Div<f64> for Vector {
    type Output = Self;
    fn div(self, rhs: f64) -> Self::Output {
        self * (1.0 / rhs)
    }
}

// ray operations
impl Ray {
    pub fn at(&self, t: f64) -> Point {
        self.origin + self.direction * t
    }
}

// hit record
impl HitRecord {
    pub fn set_face_normal(&mut self, ray: &Ray, outward_normal: &Vector) {
        self.frontal_face = ray.direction.dot_product(&outward_normal) < 0.0;
        self.normal = if self.frontal_face {
            *outward_normal
        } else {
            -1.0 * *outward_normal
        }
    }
}

// interval
impl Default for Interval {
    fn default() -> Self {
        Self(f64::NEG_INFINITY, f64::INFINITY)
    }
}

impl Interval {
    pub fn contains(&self, value: f64) -> bool {
        self.0 <= value && value <= self.1
    }

    pub fn surrounds(&self, value: f64) -> bool {
        self.0 < value && value < self.1
    }

    pub fn size(&self) -> f64 {
        self.1 - self.0
    }

    pub const EMPTY: Self = Self(f64::INFINITY, f64::NEG_INFINITY);
    pub const UNIVERSE: Self = Self(f64::NEG_INFINITY, f64::INFINITY);
}

// rgb
impl Add for RGB {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }
}

impl Mul<f64> for RGB {
    type Output = RGB;
    fn mul(self, rhs: f64) -> Self::Output {
        let r = (self.0 as f64 * rhs) as u8;
        let g = (self.1 as f64 * rhs) as u8;
        let b = (self.2 as f64 * rhs) as u8;

        Self(r, g, b)
    }
}

impl Mul<RGB> for f64 {
    type Output = RGB;
    fn mul(self, rhs: RGB) -> Self::Output {
        rhs * self
    }
}

impl RGB {
    pub fn linear_to_gamma(&self) -> Self {
        Self(
            _linear_to_gamma_component(self.0),
            _linear_to_gamma_component(self.1),
            _linear_to_gamma_component(self.2),
        )
    }
}

fn _linear_to_gamma_component(color: u8) -> u8 {
    let v = color as f64;
    let temp = v / 255.0;
    let sqrt = temp.sqrt();
    return (sqrt * 255.0) as u8;
}
