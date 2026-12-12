#[doc = "Register `SAEGPR1` reader"]
pub type R = crate::R<Saegpr1Spec>;
#[doc = "Register `SAEGPR1` writer"]
pub type W = crate::W<Saegpr1Spec>;
#[doc = "Field `STATUS` reader - PKA result status; the vendor ECDSA flow observes 0x5a on success and 0xa5 when no modular inverse exists"]
pub type StatusR = crate::FieldReader;
#[doc = "Field `STATUS` writer - PKA result status; the vendor ECDSA flow observes 0x5a on success and 0xa5 when no modular inverse exists"]
pub type StatusW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - PKA result status; the vendor ECDSA flow observes 0x5a on success and 0xa5 when no modular inverse exists"]
    #[inline(always)]
    pub fn status(&self) -> StatusR {
        StatusR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - PKA result status; the vendor ECDSA flow observes 0x5a on success and 0xa5 when no modular inverse exists"]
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
