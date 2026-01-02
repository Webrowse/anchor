use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct StakeHost<'info> {
    #[account(mut, has_one = host)]
    pub game: Account<'info, GameAccount>,
    #[account(mut)]
    pub vault: Account<'info, VaultAccount>,
    #[account(mut)]
    pub host: Signer<'info>,
}

pub fn stake_host(ctx: Context<StakeHost>) -> Result<()> {
    let amount = ctx.accounts.game.stake_amount;

    let host_info = ctx.accounts.host.to_account_info();
    let vault_info = ctx.accounts.vault.to_account_info();

    **host_info.try_borrow_mut_lamports()? -= amount;
    **vault_info.try_borrow_mut_lamports()? += amount;

    ctx.accounts.game.status = GameStatus::WaitingForJoiner;
    Ok(())
}

#[derive(Accounts)]
pub struct JoinAndStake<'info> {
    #[account(mut)]
    pub game: Account<'info, GameAccount>,
    #[account(mut)]
    pub vault: Account<'info, VaultAccount>,
    #[account(mut)]
    pub joiner: Signer<'info>,
}

pub fn join_and_stake(ctx: Context<JoinAndStake>) -> Result<()> {
    let amount = ctx.accounts.game.stake_amount;

    ctx.accounts.game.joiner = Some(ctx.accounts.joiner.key());

    let joiner_info = ctx.accounts.joiner.to_account_info();
    let vault_info = ctx.accounts.vault.to_account_info();

    **joiner_info.try_borrow_mut_lamports()? -= amount;
    **vault_info.try_borrow_mut_lamports()? += amount;

    ctx.accounts.game.status = GameStatus::Active;
    Ok(())
}
