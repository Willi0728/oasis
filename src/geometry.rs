#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;
use std::ops::{Add, Deref, DerefMut};

#[repr(C, align(8))]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Point2D {
    pub(crate) x: f32,
    pub(crate) y: f32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Vec3D {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Rotation3D {
    pub(crate) pitch: f32,
    pub(crate) yaw: f32,
    pub(crate) roll: f32,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct Triangle3D {
    pub(crate) a: Vec3D,
    pub(crate) b: Vec3D,
    pub(crate) c: Vec3D,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct Triangle2D {
    pub(crate) a: Point2D,
    pub(crate) b: Point2D,
    pub(crate) c: Point2D,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ray {
    pub(crate) origin: Point2D,
    pub(crate) direction: Vec3D,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C, align(64))]
pub(crate) struct RotationMatrix(pub(crate) [[f32; 4]; 4]);

impl Deref for RotationMatrix {
    type Target = [[f32; 4]; 4];
    /// See [Self::deref_mut()]
    /// Culminative cost: 0 instructions
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for RotationMatrix {
    /// Returns the inner contents of the rotation matrix, which is an
    /// \[\[f32; 4\]; 4\]. It is basically a no-op when compiled. For most
    /// platforms, the resulting code is only:
    ///
    /// ```asm
    ///     ret
    /// ```
    ///
    /// when it is not inlined. On most systems (including wasm), it will be
    /// inlined into the caller's function and deleted.
    ///
    /// Culminative cost: 0 instructions
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<[[f32; 4]; 4]> for RotationMatrix {
    #[inline]
    fn from(data: [[f32; 4]; 4]) -> Self {
        Self(data)
    }
}

impl Add for RotationMatrix {
    type Output = Self;
    #[inline(never)]
    fn add(self, rhs: Self) -> Self {
        let mut res = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                res[i][j] = self.0[i][j] + rhs.0[i][j];
            }
        }
        RotationMatrix(res)
    }
}

impl Point2D {
    pub(crate) fn from(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
impl Vec3D {
    pub(crate) fn from(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}
