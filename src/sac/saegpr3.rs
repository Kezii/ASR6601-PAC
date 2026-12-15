#[doc = "Register `SAEGPR3` reader"]
pub type R = crate::R<Saegpr3Spec>;
#[doc = "Register `SAEGPR3` writer"]
pub type W = crate::W<Saegpr3Spec>;
#[doc = "Field `LEN` reader - Low byte of the PKA operand length in bits"]
pub type LenR = crate::FieldReader;
#[doc = "Field `LEN` writer - Low byte of the PKA operand length in bits"]
pub type LenW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Low byte of the PKA operand length in bits"]
    #[inline(always)]
    pub fn len(&self) -> LenR {
        LenR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Low byte of the PKA operand length in bits"]
    #[inline(always)]
    pub fn len(&mut self) -> LenW<'_, Saegpr3Spec> {
        LenW::new(self, 0)
    }
}
#[doc = "PKA operand length low byte (PKAPLENL)\n\nYou can [`read`](crate::Reg::read) this register and get [`saegpr3::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saegpr3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saegpr3Spec;
impl crate::RegisterSpec for Saegpr3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saegpr3::R`](R) reader structure"]
impl crate::Readable for Saegpr3Spec {}
#[doc = "`write(|w| ..)` method takes [`saegpr3::W`](W) writer structure"]
impl crate::Writable for Saegpr3Spec {
    type Safety = crate::Unsafe;
}
