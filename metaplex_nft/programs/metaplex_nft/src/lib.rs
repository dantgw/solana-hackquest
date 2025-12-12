use anchor_lang::prelude::*;

declare_id!("Dpbci8Vrb6pAv32dp6Ayatx7D8dtdvZpyz2di1E3qsGw");

#[program]
pub mod metaplex_nft {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
