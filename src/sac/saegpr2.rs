#[doc = "Register `SAEGPR2` reader"]
pub type R = crate::R<Saegpr2Spec>;
#[doc = "Register `SAEGPR2` writer"]
pub type W = crate::W<Saegpr2Spec>;
#[doc = "Field `LEN` reader - High byte of the PKA operand length in bits"]
pub type LenR = crate::FieldReader;
#[doc = "Field `LEN` writer - High byte of the PKA operand length in bits"]
pub type LenW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - High byte of the PKA operand length in bits"]
    #[inline(always)]
    pub fn len(&self) -> LenR {
        LenR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - High byte of the PKA operand length in bits"]
    #[inline(always)]
    pub fn len(&mut self) -> LenW<'_, Saegpr2Spec> {
        LenW::new(self, 0)
    }
}
#[doc = "PKA operand length high byte (PKAPLENH)\n\nYou can [`read`](crate::Reg::read) this register and get [`saegpr2::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saegpr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saegpr2Spec;
impl crate::RegisterSpec for Saegpr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saegpr2::R`](R) reader structure"]
impl crate::Readable for Saegpr2Spec {}
#[doc = "`write(|w| ..)` method takes [`saegpr2::W`](W) writer structure"]
impl crate::Writable for Saegpr2Spec {
    type Safety = crate::Unsafe;
}
