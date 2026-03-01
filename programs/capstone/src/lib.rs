use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("7Fck7iZSQZ5ZxJbJBV8iaPonimrkBdoxp59APjugPjLC");

#[program]
pub mod capstone {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, unlock_time: i64) -> Result<()> {
        require!(
            unlock_time > Clock::get()?.unix_timestamp,
            VaultError::InvalidUnlockTime
        );

        let vault = &mut ctx.accounts.vault;
        vault.owner = ctx.accounts.owner.key();
        vault.unlock_time = unlock_time;
        vault.bump = ctx.bumps.vault;
        vault.authority_bump = ctx.bumps.vault_authority;

        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        let ix = anchor_lang::system_program::Transfer {
            from: ctx.accounts.owner.to_account_info(),
            to: ctx.accounts.vault_authority.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(ctx.accounts.system_program.to_account_info(), ix);

        system_program::transfer(cpi_ctx, amount)?;

        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        let vault = &ctx.accounts.vault;

        require!(
            Clock::get()?.unix_timestamp >= vault.unlock_time,
            VaultError::VaultLocked
        );

        let vault_key = vault.key();

        let seeds = &[b"authority", vault_key.as_ref(), &[vault.authority_bump]];

        let signer = &[&seeds[..]];

        let balance = ctx.accounts.vault_authority.to_account_info().lamports();

        let ix = anchor_lang::system_program::Transfer {
            from: ctx.accounts.vault_authority.to_account_info(),
            to: ctx.accounts.owner.to_account_info(),
        };

        let cpi_ctx =
            CpiContext::new_with_signer(ctx.accounts.system_program.to_account_info(), ix, signer);

        system_program::transfer(cpi_ctx, balance)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Vault::LEN,
        seeds = [b"vault", owner.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,

    /// CHECK: PDA authority that only holds SOL and is derived from the vault address
    #[account(
        seeds = [b"authority", vault.key().as_ref()],
        bump
    )]
    pub vault_authority: AccountInfo<'info>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut, has_one = owner)]
    pub vault: Account<'info, Vault>,

    /// CHECK: PDA authority verified via seeds and bump
    #[account(
        mut,
        seeds = [b"authority", vault.key().as_ref()],
        bump = vault.authority_bump
    )]
    pub vault_authority: AccountInfo<'info>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut, has_one = owner)]
    pub vault: Account<'info, Vault>,

    /// CHECK: PDA authority verified via seeds and bump
    #[account(
        mut,
        seeds = [b"authority", vault.key().as_ref()],
        bump = vault.authority_bump
    )]
    pub vault_authority: AccountInfo<'info>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[account]
pub struct Vault {
    pub owner: Pubkey,
    pub unlock_time: i64,
    pub bump: u8,
    pub authority_bump: u8,
}

impl Vault {
    pub const LEN: usize = 32 + 8 + 1 + 1;
}

#[error_code]
pub enum VaultError {
    #[msg("Unlock time must be in the future")]
    InvalidUnlockTime,
    #[msg("Vault is still locked")]
    VaultLocked,
}
