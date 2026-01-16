use anchor_lang::prelude::*;

declare_id!("Cp1VBPVKaAzUCczuyHQzi9aaSuKvXVnaTyxqfnLamsCu");

#[program]
pub mod piggy {
    use super::*;

    pub fn lock(ctx: Context<Lock>, amt: u64, exp: u64) -> Result<()> {
        let clock = Clock::get()?;

        require!(amt > 0, PiggyError::InvalidAmount);
        require!(exp > u64::try_from(clock.unix_timestamp).unwrap(), PiggyError::InvalidExpiration);

        let lock = &mut ctx.accounts.lock;
        lock.dst = ctx.accounts.dst.key();
        lock.exp = exp;

        // Transfer Instruction
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.payer.key(),
            &ctx.accounts.lock.key(),
            amt
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.payer.to_account_info(),
                ctx.accounts.lock.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        Ok(())
    }

    pub fn unlock(ctx: Context<Unlock>) -> Result<()> {
        let clock = Clock::get()?;
        let lock = &ctx.accounts.lock;

        // check expiration
        require!(u64::try_from(clock.unix_timestamp).unwrap() >= lock.exp, PiggyError::LockNotExpired);
        let amount = ctx.accounts.lock.to_account_info().lamports();
        
        let lock_info = ctx.accounts.lock.to_account_info();
        let dst_info = ctx.accounts.dst.to_account_info();

        let lock_lamports = lock_info.lamports();
        let dst_lamports = dst_info.lamports();

        

        // transfer all lamports to dst
        let new_lock_lamports = lock_lamports.checked_sub(amount).ok_or(PiggyError::MathOverflow)?;
        let new_dst_lamports = dst_lamports.checked_add(amount).ok_or(PiggyError::MathOverflow)?;

        **lock_info.try_borrow_mut_lamports()? = new_lock_lamports;
        **dst_info.try_borrow_mut_lamports()? = new_dst_lamports;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Lock<'info> {
    // user paying SOL
    #[account(mut)]
    pub payer: Signer<'info>,

    // PDA Piggy Bank
    #[account(
        init,
        payer = payer,
        space = 8 + LockState::INIT_SPACE,
        seeds = [b"lock", payer.key().as_ref()],
        bump
    )]
    pub lock: Account<'info, LockState>,

    ///CHECK: safe, only receives lamports
    pub dst: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>

}

#[derive(Accounts)]
pub struct Unlock<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"lock", payer.key().as_ref()],
        bump 
    )]
    pub lock: Account<'info, LockState>,

    /// CHECK: must match stored destination
    #[account(mut, address = lock.dst)]
    pub dst: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>
}

#[account]
#[derive(InitSpace)]
pub struct LockState{
    pub dst: Pubkey,
    pub exp: u64,
}

#[error_code]
pub enum PiggyError {
    #[msg("Amount Cannot be zero")]
    InvalidAmount,
    #[msg("Invalid Expiration")]
    InvalidExpiration,
    #[msg("Lock Not Expired")]
    LockNotExpired,
    #[msg("Math overflow")]
    MathOverflow,
}