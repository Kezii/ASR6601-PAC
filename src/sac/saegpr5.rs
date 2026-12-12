#[doc = "Register `SAEGPR5` reader"]
pub type R = crate::R<Saegpr5Spec>;
#[doc = "Register `SAEGPR5` writer"]
pub type W = crate::W<Saegpr5Spec>;
#[doc = "Field `LEN` reader - Low byte of the PKA exponent length in bits"]
pub type LenR = crate::FieldReader;
#[doc = "Field `LEN` writer - Low byte of the PKA exponent length in bits"]
pub type LenW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Low byte of the PKA exponent length in bits"]
    #[inline(always)]
    pub fn len(&self) -> LenR {
        LenR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Low byte of the PKA exponent length in bits"]
    #[inline(always)]
    pub fn len(&mut self) -> LenW<'_, Saegpr5Spec> {
        LenW::new(self, 0)
    }
}
#[doc = "PKA exponent length low byte (PKAELENL)\n\nYou can [`read`](crate::Reg::read) this register and get [`saegpr5::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saegpr5::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saegpr5Spec;
impl crate::RegisterSpec for Saegpr5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saegpr5::R`](R) reader structure"]
impl crate::Readable for Saegpr5Spec {}
#[doc = "`write(|w| ..)` method takes [`saegpr5::W`](W) writer structure"]
impl crate::Writable for Saegpr5Spec {
    type Safety = crate::Unsafe;
}
