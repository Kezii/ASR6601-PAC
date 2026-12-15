#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    p: P,
    _reserved1: [u8; 0x24],
    a: A,
    _reserved2: [u8; 0x24],
    k: K,
    _reserved3: [u8; 0x24],
    q0x: Q0x,
    _reserved4: [u8; 0x24],
    q1x: Q1x,
    _reserved5: [u8; 0x0514],
    mask: Mask,
    _reserved6: [u8; 0x80],
    q0y: Q0y,
    _reserved7: [u8; 0x24],
    q1y: Q1y,
}
impl RegisterBlock {
    #[doc = "0x00..0x20 - ECC P operand window"]
    #[inline(always)]
    pub const fn p(&self) -> &P {
        &self.p
    }
    #[doc = "0x44..0x64 - ECC A curve parameter window"]
    #[inline(always)]
    pub const fn a(&self) -> &A {
        &self.a
    }
    #[doc = "0x88..0xa8 - ECC K scalar window"]
    #[inline(always)]
    pub const fn k(&self) -> &K {
        &self.k
    }
    #[doc = "0xcc..0xec - ECC Q0 X coordinate window"]
    #[inline(always)]
    pub const fn q0x(&self) -> &Q0x {
        &self.q0x
    }
    #[doc = "0x110..0x130 - ECC Q1 X coordinate window"]
    #[inline(always)]
    pub const fn q1x(&self) -> &Q1x {
        &self.q1x
    }
    #[doc = "0x644..0x64c - ECC mask window"]
    #[inline(always)]
    pub const fn mask(&self) -> &Mask {
        &self.mask
    }
    #[doc = "0x6cc..0x6ec - ECC Q0 Y coordinate window"]
    #[inline(always)]
    pub const fn q0y(&self) -> &Q0y {
        &self.q0y
    }
    #[doc = "0x710..0x730 - ECC Q1 Y coordinate window"]
    #[inline(always)]
    pub const fn q1y(&self) -> &Q1y {
        &self.q1y
    }
}
#[doc = "ECC P operand window"]
pub use self::p::P;
#[doc = r"Cluster"]
#[doc = "ECC P operand window"]
pub mod p;
#[doc = "ECC A curve parameter window"]
pub use self::a::A;
#[doc = r"Cluster"]
#[doc = "ECC A curve parameter window"]
pub mod a;
#[doc = "ECC K scalar window"]
pub use self::k::K;
#[doc = r"Cluster"]
#[doc = "ECC K scalar window"]
pub mod k;
#[doc = "ECC Q0 X coordinate window"]
pub use self::q0x::Q0x;
#[doc = r"Cluster"]
#[doc = "ECC Q0 X coordinate window"]
pub mod q0x;
#[doc = "ECC Q0 Y coordinate window"]
pub use self::q0y::Q0y;
#[doc = r"Cluster"]
#[doc = "ECC Q0 Y coordinate window"]
pub mod q0y;
#[doc = "ECC Q1 X coordinate window"]
pub use self::q1x::Q1x;
#[doc = r"Cluster"]
#[doc = "ECC Q1 X coordinate window"]
pub mod q1x;
#[doc = "ECC Q1 Y coordinate window"]
pub use self::q1y::Q1y;
#[doc = r"Cluster"]
#[doc = "ECC Q1 Y coordinate window"]
pub mod q1y;
#[doc = "ECC mask window"]
pub use self::mask::Mask;
#[doc = r"Cluster"]
#[doc = "ECC mask window"]
pub mod mask;
