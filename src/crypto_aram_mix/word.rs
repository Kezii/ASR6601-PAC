#[doc = "Register `WORD%s` reader"]
pub type R = crate::R<WordSpec>;
#[doc = "Register `WORD%s` writer"]
pub type W = crate::W<WordSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "Crypto ARAM 32-bit word\n\nYou can [`read`](crate::Reg::read) this register and get [`word::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`word::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WordSpec;
impl crate::RegisterSpec for WordSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`word::R`](R) reader structure"]
impl crate::Readable for WordSpec {}
#[doc = "`write(|w| ..)` method takes [`word::W`](W) writer structure"]
impl crate::Writable for WordSpec {
    type Safety = crate::Unsafe;
}
