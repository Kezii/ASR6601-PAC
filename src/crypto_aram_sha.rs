#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ve: Ve,
    wd: Wd,
    _reserved2: [u8; 0x02b0],
    vad: Vad,
    k: K,
}
impl RegisterBlock {
    #[doc = "0x00..0x10 - SHA VE state window"]
    #[inline(always)]
    pub const fn ve(&self) -> &Ve {
        &self.ve
    }
    #[doc = "0x10..0x50 - SHA WD block window"]
    #[inline(always)]
    pub const fn wd(&self) -> &Wd {
        &self.wd
    }
    #[doc = "0x300..0x310 - SHA VAD state window"]
    #[inline(always)]
    pub const fn vad(&self) -> &Vad {
        &self.vad
    }
    #[doc = "0x310..0x410 - SHA K constant window"]
    #[inline(always)]
    pub const fn k(&self) -> &K {
        &self.k
    }
}
#[doc = "SHA VE state window"]
pub use self::ve::Ve;
#[doc = r"Cluster"]
#[doc = "SHA VE state window"]
pub mod ve;
#[doc = "SHA WD block window"]
pub use self::wd::Wd;
#[doc = r"Cluster"]
#[doc = "SHA WD block window"]
pub mod wd;
#[doc = "SHA VAD state window"]
pub use self::vad::Vad;
#[doc = r"Cluster"]
#[doc = "SHA VAD state window"]
pub mod vad;
#[doc = "SHA K constant window"]
pub use self::k::K;
#[doc = r"Cluster"]
#[doc = "SHA K constant window"]
pub mod k;
