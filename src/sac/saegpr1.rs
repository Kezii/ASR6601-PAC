#[doc = "Register `SAEGPR1` reader"]
pub type R = crate::R<Saegpr1Spec>;
#[doc = "Register `SAEGPR1` writer"]
pub type W = crate::W<Saegpr1Spec>;
#[doc = "PKA result status; 0x5a on success and 0xa5 when no modular inverse exists; other values are reserved/unmapped"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Status {
    #[doc = "90: PKA command completed successfully"]
    Success = 90,
    #[doc = "165: No modular inverse exists"]
    NoInverse = 165,
}
impl From<Status> for u8 {
    #[inline(always)]
    fn from(variant: Status) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Status {
    type Ux = u8;
}
impl crate::IsEnum for Status {}
#[doc = "Field `STATUS` reader - PKA result status; 0x5a on success and 0xa5 when no modular inverse exists; other values are reserved/unmapped"]
pub type StatusR = crate::FieldReader<Status>;
impl StatusR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Status> {
        match self.bits {
            90 => Some(Status::Success),
            165 => Some(Status::NoInverse),
            _ => None,
        }
    }
    #[doc = "PKA command completed successfully"]
    #[inline(always)]
    pub fn is_success(&self) -> bool {
        *self == Status::Success
    }
    #[doc = "No modular inverse exists"]
    #[inline(always)]
    pub fn is_no_inverse(&self) -> bool {
        *self == Status::NoInverse
    }
}
#[doc = "Field `STATUS` writer - PKA result status; 0x5a on success and 0xa5 when no modular inverse exists; other values are reserved/unmapped"]
pub type StatusW<'a, REG> = crate::FieldWriter<'a, REG, 8, Status>;
impl<'a, REG> StatusW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "PKA command completed successfully"]
    #[inline(always)]
    pub fn success(self) -> &'a mut crate::W<REG> {
        self.variant(Status::Success)
    }
    #[doc = "No modular inverse exists"]
    #[inline(always)]
    pub fn no_inverse(self) -> &'a mut crate::W<REG> {
        self.variant(Status::NoInverse)
    }
}
impl R {
    #[doc = "Bits 0:7 - PKA result status; 0x5a on success and 0xa5 when no modular inverse exists; other values are reserved/unmapped"]
    #[inline(always)]
    pub fn status(&self) -> StatusR {
        StatusR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - PKA result status; 0x5a on success and 0xa5 when no modular inverse exists; other values are reserved/unmapped"]
    #[inline(always)]
    pub fn status(&mut self) -> StatusW<'_, Saegpr1Spec> {
        StatusW::new(self, 0)
    }
}
#[doc = "PKA status register (PKASR)\n\nYou can [`read`](crate::Reg::read) this register and get [`saegpr1::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saegpr1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saegpr1Spec;
impl crate::RegisterSpec for Saegpr1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saegpr1::R`](R) reader structure"]
impl crate::Readable for Saegpr1Spec {}
#[doc = "`write(|w| ..)` method takes [`saegpr1::W`](W) writer structure"]
impl crate::Writable for Saegpr1Spec {
    type Safety = crate::Unsafe;
}
