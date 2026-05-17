use std::ops::{Add, Div, Mul, Sub};

pub struct RGB(pub u8, pub u8, pub u8);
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
    pub frontal_face: bool
}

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
        self.normal = if self.frontal_face { *outward_normal } else { -1.0 * *outward_normal }
    }
}