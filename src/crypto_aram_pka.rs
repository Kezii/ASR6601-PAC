#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    p: P,
    _reserved1: [u8; 0xe0],
    e: E,
    _reserved2: [u8; 0xe0],
    a: A,
    _reserved3: [u8; 0x03e0],
    h: H,
    _reserved4: [u8; 0x010c],
    d: D,
    _reserved5: [u8; 0xb4],
    b: B,
}
impl RegisterBlock {
    #[doc = "0x00..0x20 - PKA/RSA P operand window"]
    #[inline(always)]
    pub const fn p(&self) -> &P {
        &self.p
    }
    #[doc = "0x100..0x120 - PKA/RSA E exponent window"]
    #[inline(always)]
    pub const fn e(&self) -> &E {
        &self.e
    }
    #[doc = "0x200..0x220 - PKA/RSA A operand window"]
    #[inline(always)]
    pub const fn a(&self) -> &A {
        &self.a
    }
    #[doc = "0x600..0x620 - PKA/RSA H operand window"]
    #[inline(always)]
    pub const fn h(&self) -> &H {
        &self.h
    }
    #[doc = "0x72c..0x74c - PKA/RSA D operand window"]
    #[inline(always)]
    pub const fn d(&self) -> &D {
        &self.d
    }
    #[doc = "0x800..0x820 - PKA/RSA B operand window"]
    #[inline(always)]
    pub const fn b(&self) -> &B {
        &self.b
    }
}
#[doc = "PKA/RSA P operand window"]
pub use self::p::P;
#[doc = r"Cluster"]
#[doc = "PKA/RSA P operand window"]
pub mod p;
#[doc = "PKA/RSA E exponent window"]
pub use self::e::E;
#[doc = r"Cluster"]
#[doc = "PKA/RSA E exponent window"]
pub mod e;
#[doc = "PKA/RSA A operand window"]
pub use self::a::A;
#[doc = r"Cluster"]
#[doc = "PKA/RSA A operand window"]
pub mod a;
#[doc = "PKA/RSA H operand window"]
pub use self::h::H;
#[doc = r"Cluster"]
#[doc = "PKA/RSA H operand window"]
pub mod h;
#[doc = "PKA/RSA D operand window"]
pub use self::d::D;
#[doc = r"Cluster"]
#[doc = "PKA/RSA D operand window"]
pub mod d;
#[doc = "PKA/RSA B operand window"]
pub use self::b::B;
#[doc = r"Cluster"]
#[doc = "PKA/RSA B operand window"]
pub mod b;
