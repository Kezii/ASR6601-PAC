#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    word: [Word; 1024],
}
impl RegisterBlock {
    #[doc = "0x00..0x1000 - Crypto ARAM 32-bit word"]
    #[inline(always)]
    pub const fn word(&self, n: usize) -> &Word {
        &self.word[n]
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x1000 - Crypto ARAM 32-bit word"]
    #[inline(always)]
    pub fn word_iter(&self) -> impl Iterator<Item = &Word> {
        self.word.iter()
    }
}
#[doc = "WORD (rw) register accessor: Crypto ARAM 32-bit word\n\nYou can [`read`](crate::Reg::read) this register and get [`word::R`]. You can [`write_with_zero`](crate::Reg::write_with_zero) this register using [`word::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@word`] module"]
#[doc(alias = "WORD")]
pub type Word = crate::Reg<word::WordSpec>;
#[doc = "Crypto ARAM 32-bit word"]
pub mod word;
