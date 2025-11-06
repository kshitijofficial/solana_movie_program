//what is IsInitialized?
use anchor_lang::{prelude::*, solana_program::program_pack::IsInitialized};
#[account]
#[derive(InitSpace)]
pub struct MovieAccountState {
    pub is_initialized: bool,
    pub rating: u8,
    #[max_len(50)]
    pub title: String,
    #[max_len(200)]
    pub description: String,
}

impl IsInitialized for MovieAccountState {
    fn is_initialized(&self) -> bool {
        self.is_initialized
    }
}
