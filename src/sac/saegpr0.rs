#[doc = "Register `SAEGPR0` reader"]
pub type R = crate::R<Saegpr0Spec>;
#[doc = "Register `SAEGPR0` writer"]
pub type W = crate::W<Saegpr0Spec>;
#[doc = "PKA command, active in PKA mode"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PkaCmd {
    #[doc = "0: Long addition"]
    LongAdd = 0,
    #[doc = "1: Long subtraction"]
    LongSub = 1,
    #[doc = "2: Long left shift"]
    LongLshift = 2,
    #[doc = "3: Long right shift"]
    LongRshift = 3,
    #[doc = "4: Long compare"]
    LongCmp = 4,
    #[doc = "5: Modular addition"]
    ModAdd = 5,
    #[doc = "6: Modular subtraction"]
    ModSub = 6,
    #[doc = "7: Modular subtraction with a result less than p"]
    ModPsub = 7,
    #[doc = "8: Long multiplication"]
    LongMul = 8,
    #[doc = "9: Modular inverse"]
    ModInv = 9,
    #[doc = "10: Modular inverse initialization"]
    ModInvInit = 10,
    #[doc = "16: Modular multiplication precomputation"]
    ModMulPre = 16,
    #[doc = "17: Modular multiplication initialization"]
    ModMulInit = 17,
    #[doc = "32: Integer modular multiplication"]
    IntModMul = 32,
    #[doc = "33: Montgomery modular multiplication"]
    MgModMul = 33,
    #[doc = "34: Montgomery modular square"]
    MgModSqr = 34,
    #[doc = "36: Quick modular exponentiation"]
    QMode = 36,
    #[doc = "37: Secure modular exponentiation, one check"]
    S1Mode = 37,
    #[doc = "38: Quick modular exponentiation, two checks"]
    S2Mode = 38,
    #[doc = "48: ECC prime-field point addition"]
    EccPadd = 48,
    #[doc = "49: ECC prime-field point doubling"]
    EccPdouble = 49,
    #[doc = "50: ECC prime-field security multiplication"]
    EccPsmul = 50,
    #[doc = "51: ECC prime-field quick multiplication"]
    EccPqmul = 51,
    #[doc = "64: Division"]
    Div = 64,
}
impl From<PkaCmd> for u8 {
    #[inline(always)]
    fn from(variant: PkaCmd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PkaCmd {
    type Ux = u8;
}
impl crate::IsEnum for PkaCmd {}
#[doc = "Field `PKA_CMD` reader - PKA command, active in PKA mode"]
pub type PkaCmdR = crate::FieldReader<PkaCmd>;
impl PkaCmdR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<PkaCmd> {
        match self.bits {
            0 => Some(PkaCmd::LongAdd),
            1 => Some(PkaCmd::LongSub),
            2 => Some(PkaCmd::LongLshift),
            3 => Some(PkaCmd::LongRshift),
            4 => Some(PkaCmd::LongCmp),
            5 => Some(PkaCmd::ModAdd),
            6 => Some(PkaCmd::ModSub),
            7 => Some(PkaCmd::ModPsub),
            8 => Some(PkaCmd::LongMul),
            9 => Some(PkaCmd::ModInv),
            10 => Some(PkaCmd::ModInvInit),
            16 => Some(PkaCmd::ModMulPre),
            17 => Some(PkaCmd::ModMulInit),
            32 => Some(PkaCmd::IntModMul),
            33 => Some(PkaCmd::MgModMul),
            34 => Some(PkaCmd::MgModSqr),
            36 => Some(PkaCmd::QMode),
            37 => Some(PkaCmd::S1Mode),
            38 => Some(PkaCmd::S2Mode),
            48 => Some(PkaCmd::EccPadd),
            49 => Some(PkaCmd::EccPdouble),
            50 => Some(PkaCmd::EccPsmul),
            51 => Some(PkaCmd::EccPqmul),
            64 => Some(PkaCmd::Div),
            _ => None,
        }
    }
    #[doc = "Long addition"]
    #[inline(always)]
    pub fn is_long_add(&self) -> bool {
        *self == PkaCmd::LongAdd
    }
    #[doc = "Long subtraction"]
    #[inline(always)]
    pub fn is_long_sub(&self) -> bool {
        *self == PkaCmd::LongSub
    }
    #[doc = "Long left shift"]
    #[inline(always)]
    pub fn is_long_lshift(&self) -> bool {
        *self == PkaCmd::LongLshift
    }
    #[doc = "Long right shift"]
    #[inline(always)]
    pub fn is_long_rshift(&self) -> bool {
        *self == PkaCmd::LongRshift
    }
    #[doc = "Long compare"]
    #[inline(always)]
    pub fn is_long_cmp(&self) -> bool {
        *self == PkaCmd::LongCmp
    }
    #[doc = "Modular addition"]
    #[inline(always)]
    pub fn is_mod_add(&self) -> bool {
        *self == PkaCmd::ModAdd
    }
    #[doc = "Modular subtraction"]
    #[inline(always)]
    pub fn is_mod_sub(&self) -> bool {
        *self == PkaCmd::ModSub
    }
    #[doc = "Modular subtraction with a result less than p"]
    #[inline(always)]
    pub fn is_mod_psub(&self) -> bool {
        *self == PkaCmd::ModPsub
    }
    #[doc = "Long multiplication"]
    #[inline(always)]
    pub fn is_long_mul(&self) -> bool {
        *self == PkaCmd::LongMul
    }
    #[doc = "Modular inverse"]
    #[inline(always)]
    pub fn is_mod_inv(&self) -> bool {
        *self == PkaCmd::ModInv
    }
    #[doc = "Modular inverse initialization"]
    #[inline(always)]
    pub fn is_mod_inv_init(&self) -> bool {
        *self == PkaCmd::ModInvInit
    }
    #[doc = "Modular multiplication precomputation"]
    #[inline(always)]
    pub fn is_mod_mul_pre(&self) -> bool {
        *self == PkaCmd::ModMulPre
    }
    #[doc = "Modular multiplication initialization"]
    #[inline(always)]
    pub fn is_mod_mul_init(&self) -> bool {
        *self == PkaCmd::ModMulInit
    }
    #[doc = "Integer modular multiplication"]
    #[inline(always)]
    pub fn is_int_mod_mul(&self) -> bool {
        *self == PkaCmd::IntModMul
    }
    #[doc = "Montgomery modular multiplication"]
    #[inline(always)]
    pub fn is_mg_mod_mul(&self) -> bool {
        *self == PkaCmd::MgModMul
    }
    #[doc = "Montgomery modular square"]
    #[inline(always)]
    pub fn is_mg_mod_sqr(&self) -> bool {
        *self == PkaCmd::MgModSqr
    }
    #[doc = "Quick modular exponentiation"]
    #[inline(always)]
    pub fn is_q_mode(&self) -> bool {
        *self == PkaCmd::QMode
    }
    #[doc = "Secure modular exponentiation, one check"]
    #[inline(always)]
    pub fn is_s1_mode(&self) -> bool {
        *self == PkaCmd::S1Mode
    }
    #[doc = "Quick modular exponentiation, two checks"]
    #[inline(always)]
    pub fn is_s2_mode(&self) -> bool {
        *self == PkaCmd::S2Mode
    }
    #[doc = "ECC prime-field point addition"]
    #[inline(always)]
    pub fn is_ecc_padd(&self) -> bool {
        *self == PkaCmd::EccPadd
    }
    #[doc = "ECC prime-field point doubling"]
    #[inline(always)]
    pub fn is_ecc_pdouble(&self) -> bool {
        *self == PkaCmd::EccPdouble
    }
    #[doc = "ECC prime-field security multiplication"]
    #[inline(always)]
    pub fn is_ecc_psmul(&self) -> bool {
        *self == PkaCmd::EccPsmul
    }
    #[doc = "ECC prime-field quick multiplication"]
    #[inline(always)]
    pub fn is_ecc_pqmul(&self) -> bool {
        *self == PkaCmd::EccPqmul
    }
    #[doc = "Division"]
    #[inline(always)]
    pub fn is_div(&self) -> bool {
        *self == PkaCmd::Div
    }
}
#[doc = "Field `PKA_CMD` writer - PKA command, active in PKA mode"]
pub type PkaCmdW<'a, REG> = crate::FieldWriter<'a, REG, 7, PkaCmd>;
impl<'a, REG> PkaCmdW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Long addition"]
    #[inline(always)]
    pub fn long_add(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::LongAdd)
    }
    #[doc = "Long subtraction"]
    #[inline(always)]
    pub fn long_sub(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::LongSub)
    }
    #[doc = "Long left shift"]
    #[inline(always)]
    pub fn long_lshift(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::LongLshift)
    }
    #[doc = "Long right shift"]
    #[inline(always)]
    pub fn long_rshift(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::LongRshift)
    }
    #[doc = "Long compare"]
    #[inline(always)]
    pub fn long_cmp(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::LongCmp)
    }
    #[doc = "Modular addition"]
    #[inline(always)]
    pub fn mod_add(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModAdd)
    }
    #[doc = "Modular subtraction"]
    #[inline(always)]
    pub fn mod_sub(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModSub)
    }
    #[doc = "Modular subtraction with a result less than p"]
    #[inline(always)]
    pub fn mod_psub(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModPsub)
    }
    #[doc = "Long multiplication"]
    #[inline(always)]
    pub fn long_mul(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::LongMul)
    }
    #[doc = "Modular inverse"]
    #[inline(always)]
    pub fn mod_inv(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModInv)
    }
    #[doc = "Modular inverse initialization"]
    #[inline(always)]
    pub fn mod_inv_init(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModInvInit)
    }
    #[doc = "Modular multiplication precomputation"]
    #[inline(always)]
    pub fn mod_mul_pre(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModMulPre)
    }
    #[doc = "Modular multiplication initialization"]
    #[inline(always)]
    pub fn mod_mul_init(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::ModMulInit)
    }
    #[doc = "Integer modular multiplication"]
    #[inline(always)]
    pub fn int_mod_mul(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::IntModMul)
    }
    #[doc = "Montgomery modular multiplication"]
    #[inline(always)]
    pub fn mg_mod_mul(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::MgModMul)
    }
    #[doc = "Montgomery modular square"]
    #[inline(always)]
    pub fn mg_mod_sqr(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::MgModSqr)
    }
    #[doc = "Quick modular exponentiation"]
    #[inline(always)]
    pub fn q_mode(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::QMode)
    }
    #[doc = "Secure modular exponentiation, one check"]
    #[inline(always)]
    pub fn s1_mode(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::S1Mode)
    }
    #[doc = "Quick modular exponentiation, two checks"]
    #[inline(always)]
    pub fn s2_mode(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::S2Mode)
    }
    #[doc = "ECC prime-field point addition"]
    #[inline(always)]
    pub fn ecc_padd(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::EccPadd)
    }
    #[doc = "ECC prime-field point doubling"]
    #[inline(always)]
    pub fn ecc_pdouble(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::EccPdouble)
    }
    #[doc = "ECC prime-field security multiplication"]
    #[inline(always)]
    pub fn ecc_psmul(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::EccPsmul)
    }
    #[doc = "ECC prime-field quick multiplication"]
    #[inline(always)]
    pub fn ecc_pqmul(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::EccPqmul)
    }
    #[doc = "Division"]
    #[inline(always)]
    pub fn div(self) -> &'a mut crate::W<REG> {
        self.variant(PkaCmd::Div)
    }
}
#[doc = "Hash algorithm, active in hash mode"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum HashAlg {
    #[doc = "0: SHA-1"]
    Sha1 = 0,
    #[doc = "1: SHA-224"]
    Sha224 = 1,
    #[doc = "2: SHA-256"]
    Sha256 = 2,
    #[doc = "3: SHA-384"]
    Sha384 = 3,
    #[doc = "4: SHA-512"]
    Sha512 = 4,
    #[doc = "7: SM3"]
    Sm3 = 7,
}
impl From<HashAlg> for u8 {
    #[inline(always)]
    fn from(variant: HashAlg) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for HashAlg {
    type Ux = u8;
}
impl crate::IsEnum for HashAlg {}
#[doc = "Field `HASH_ALG` reader - Hash algorithm, active in hash mode"]
pub type HashAlgR = crate::FieldReader<HashAlg>;
impl HashAlgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<HashAlg> {
        match self.bits {
            0 => Some(HashAlg::Sha1),
            1 => Some(HashAlg::Sha224),
            2 => Some(HashAlg::Sha256),
            3 => Some(HashAlg::Sha384),
            4 => Some(HashAlg::Sha512),
            7 => Some(HashAlg::Sm3),
            _ => None,
        }
    }
    #[doc = "SHA-1"]
    #[inline(always)]
    pub fn is_sha1(&self) -> bool {
        *self == HashAlg::Sha1
    }
    #[doc = "SHA-224"]
    #[inline(always)]
    pub fn is_sha224(&self) -> bool {
        *self == HashAlg::Sha224
    }
    #[doc = "SHA-256"]
    #[inline(always)]
    pub fn is_sha256(&self) -> bool {
        *self == HashAlg::Sha256
    }
    #[doc = "SHA-384"]
    #[inline(always)]
    pub fn is_sha384(&self) -> bool {
        *self == HashAlg::Sha384
    }
    #[doc = "SHA-512"]
    #[inline(always)]
    pub fn is_sha512(&self) -> bool {
        *self == HashAlg::Sha512
    }
    #[doc = "SM3"]
    #[inline(always)]
    pub fn is_sm3(&self) -> bool {
        *self == HashAlg::Sm3
    }
}
#[doc = "Field `HASH_ALG` writer - Hash algorithm, active in hash mode"]
pub type HashAlgW<'a, REG> = crate::FieldWriter<'a, REG, 7, HashAlg>;
impl<'a, REG> HashAlgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SHA-1"]
    #[inline(always)]
    pub fn sha1(self) -> &'a mut crate::W<REG> {
        self.variant(HashAlg::Sha1)
    }
    #[doc = "SHA-224"]
    #[inline(always)]
    pub fn sha224(self) -> &'a mut crate::W<REG> {
        self.variant(HashAlg::Sha224)
    }
    #[doc = "SHA-256"]
    #[inline(always)]
    pub fn sha256(self) -> &'a mut crate::W<REG> {
        self.variant(HashAlg::Sha256)
    }
    #[doc = "SHA-384"]
    #[inline(always)]
    pub fn sha384(self) -> &'a mut crate::W<REG> {
        self.variant(HashAlg::Sha384)
    }
    #[doc = "SHA-512"]
    #[inline(always)]
    pub fn sha512(self) -> &'a mut crate::W<REG> {
        self.variant(HashAlg::Sha512)
    }
    #[doc = "SM3"]
    #[inline(always)]
    pub fn sm3(self) -> &'a mut crate::W<REG> {
        self.variant(HashAlg::Sm3)
    }
}
#[doc = "Field `RUN` reader - Start the selected PKA command or hash operation"]
pub type RunR = crate::BitReader;
#[doc = "Field `RUN` writer - Start the selected PKA command or hash operation"]
pub type RunW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - PKA command, active in PKA mode"]
    #[inline(always)]
    pub fn pka_cmd(&self) -> PkaCmdR {
        PkaCmdR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 0:6 - Hash algorithm, active in hash mode"]
    #[inline(always)]
    pub fn hash_alg(&self) -> HashAlgR {
        HashAlgR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - Start the selected PKA command or hash operation"]
    #[inline(always)]
    pub fn run(&self) -> RunR {
        RunR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - PKA command, active in PKA mode"]
    #[inline(always)]
    pub fn pka_cmd(&mut self) -> PkaCmdW<'_, Saegpr0Spec> {
        PkaCmdW::new(self, 0)
    }
    #[doc = "Bits 0:6 - Hash algorithm, active in hash mode"]
    #[inline(always)]
    pub fn hash_alg(&mut self) -> HashAlgW<'_, Saegpr0Spec> {
        HashAlgW::new(self, 0)
    }
    #[doc = "Bit 7 - Start the selected PKA command or hash operation"]
    #[inline(always)]
    pub fn run(&mut self) -> RunW<'_, Saegpr0Spec> {
        RunW::new(self, 7)
    }
}
#[doc = "PKA control register (PKACR) / hash control register (HASHCR)\n\nYou can [`read`](crate::Reg::read) this register and get [`saegpr0::R`](R). You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`saegpr0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Saegpr0Spec;
impl crate::RegisterSpec for Saegpr0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`saegpr0::R`](R) reader structure"]
impl crate::Readable for Saegpr0Spec {}
#[doc = "`write(|w| ..)` method takes [`saegpr0::W`](W) writer structure"]
impl crate::Writable for Saegpr0Spec {
    type Safety = crate::Unsafe;
}
