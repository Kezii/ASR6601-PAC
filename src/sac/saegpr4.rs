#[doc = "Register `SAEGPR4` reader"]
pub type R = crate::R<Saegpr4Spec>;
#[doc = "Register `SAEGPR4` writer"]
pub type W = crate::W<Saegpr4Spec>;
#[doc = "Field `LEN` reader - High byte of the PKA exponent length in bits"]
pub type LenR = crate::FieldReader;
#[doc = "Field `LEN` writer - High byte of the PKA exponent length in bits"]
pub type LenW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - High byte of the PKA exponent length in bits"]
    #[inline(always)]
    pub fn len(&self) -> LenR {
        LenR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - High byte of the PKA exponent length in bits"]
    #[inline(always)]
    pub fn len(&mut self) -> LenW<'_, Saegpr4Spec> {
        LenW::new(self, 0)
    }
}
#[doc = "PKA exponent length high byte (PKAELENH)\n\nYou can [`read`](crate::Reg::read) this register and get [`saegpr4::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saegpr4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saegpr4Spec;
impl crate::RegisterSpec for Saegpr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saegpr4::R`](R) reader structure"]
impl crate::Readable for Saegpr4Spec {}
#[doc = "`write(|w| ..)` method takes [`saegpr4::W`](W) writer structure"]
impl crate::Writable for Saegpr4Spec {
    type Safety = crate::Unsafe;
}
