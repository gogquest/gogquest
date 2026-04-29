use anchor_lang::prelude::*;

declare_id!("PLACEHOLDER_PROGRAM_ID");

#[program]
pub mod gogquest {
    use super::*;

    /// Create a new quest and lock SOL reward in escrow PDA
    pub fn create_quest(
        ctx: Context<CreateQuest>,
        title: String,
        description: String,
        category: String,
        reward_lamports: u64,
        deadline: i64,
    ) -> Result<()> {
        require!(title.len() <= 80, GogError::TitleTooLong);
        require!(description.len() <= 2000, GogError::DescriptionTooLong);
        require!(reward_lamports > 0, GogError::InvalidReward);
        require!(deadline > Clock::get()?.unix_timestamp, GogError::InvalidDeadline);

        let quest = &mut ctx.accounts.quest;
        quest.poster       = ctx.accounts.poster.key();
        quest.title        = title;
        quest.description  = description;
        quest.category     = category;
        quest.reward       = reward_lamports;
        quest.deadline     = deadline;
        quest.status       = QuestStatus::Open;
        quest.hunter       = Pubkey::default();
        quest.bump         = ctx.bumps.quest;

        // Transfer SOL from poster to escrow PDA
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.poster.key(),
            &ctx.accounts.escrow.key(),
            reward_lamports,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.poster.to_account_info(),
                ctx.accounts.escrow.to_account_info(),
            ],
        )?;

        emit!(QuestCreated {
            quest_id: quest.key(),
            poster:   quest.poster,
            reward:   reward_lamports,
            deadline,
        });

        Ok(())
    }

    /// Hunter claims an open quest
    pub fn claim_quest(ctx: Context<ClaimQuest>) -> Result<()> {
        let quest = &mut ctx.accounts.quest;
        require!(quest.status == QuestStatus::Open, GogError::QuestNotOpen);
        require!(
            Clock::get()?.unix_timestamp < quest.deadline,
            GogError::QuestExpired
        );

        quest.status = QuestStatus::Claimed;
        quest.hunter = ctx.accounts.hunter.key();

        emit!(QuestClaimed {
            quest_id: quest.key(),
            hunter:   quest.hunter,
        });

        Ok(())
    }

    /// Hunter submits deliverable (IPFS CID stored on-chain)
    pub fn submit_quest(
        ctx: Context<SubmitQuest>,
        deliverable_cid: String,
        notes: String,
    ) -> Result<()> {
        let quest = &mut ctx.accounts.quest;
        require!(quest.status == QuestStatus::Claimed, GogError::QuestNotClaimed);
        require!(quest.hunter == ctx.accounts.hunter.key(), GogError::NotQuestHunter);
        require!(deliverable_cid.len() <= 200, GogError::CidTooLong);

        let submission = &mut ctx.accounts.submission;
        submission.quest          = quest.key();
        submission.hunter         = ctx.accounts.hunter.key();
        submission.deliverable_cid = deliverable_cid;
        submission.notes          = notes;
        submission.verdict        = Verdict::Pending;
        submission.submitted_at   = Clock::get()?.unix_timestamp;
        submission.bump           = ctx.bumps.submission;

        quest.status = QuestStatus::Submitted;

        emit!(QuestSubmitted {
            quest_id:   quest.key(),
            hunter:     submission.hunter,
            submission: submission.key(),
        });

        Ok(())
    }

    /// Corvus resolves quest — Gold releases escrow, Grave returns it
    pub fn resolve_quest(
        ctx: Context<ResolveQuest>,
        verdict: Verdict,
        verdict_note: String,
    ) -> Result<()> {
        let submission = &mut ctx.accounts.submission;
        require!(submission.verdict == Verdict::Pending, GogError::AlreadyResolved);

        submission.verdict      = verdict.clone();
        submission.verdict_note = verdict_note;

        let quest = &mut ctx.accounts.quest;
        let reward = quest.reward;

        match verdict {
            Verdict::Gold => {
                // Release escrow to hunter
                **ctx.accounts.escrow.try_borrow_mut_lamports()? -= reward;
                **ctx.accounts.hunter.try_borrow_mut_lamports()? += reward;
                quest.status = QuestStatus::Completed;
            }
            Verdict::Grave => {
                // Return escrow to poster
                **ctx.accounts.escrow.try_borrow_mut_lamports()? -= reward;
                **ctx.accounts.poster.try_borrow_mut_lamports()? += reward;
                quest.status = QuestStatus::Failed;
            }
            Verdict::Pending => return Err(GogError::InvalidVerdict.into()),
        }

        emit!(QuestResolved {
            quest_id: quest.key(),
            verdict:  submission.verdict.clone(),
        });

        Ok(())
    }

    /// Quest giver cancels unclaimed quest and recovers SOL
    pub fn cancel_quest(ctx: Context<CancelQuest>) -> Result<()> {
        let quest = &mut ctx.accounts.quest;
        require!(quest.status == QuestStatus::Open, GogError::QuestNotOpen);
        require!(quest.poster == ctx.accounts.poster.key(), GogError::NotQuestPoster);

        let reward = quest.reward;

        // Protocol fee: 0.1%
        let fee = reward / 1000;
        let refund = reward - fee;

        **ctx.accounts.escrow.try_borrow_mut_lamports()? -= reward;
        **ctx.accounts.poster.try_borrow_mut_lamports()? += refund;
        // fee stays in escrow / goes to protocol treasury

        quest.status = QuestStatus::Cancelled;

        Ok(())
    }
}

// ── Accounts ──────────────────────────────────────────────────────────────────

#[derive(Accounts)]
#[instruction(title: String)]
pub struct CreateQuest<'info> {
    #[account(
        init,
        payer = poster,
        space = QuestAccount::LEN,
        seeds = [b"quest", poster.key().as_ref(), title.as_bytes()],
        bump
    )]
    pub quest: Account<'info, QuestAccount>,

    #[account(
        init,
        payer = poster,
        space = 8,
        seeds = [b"escrow", quest.key().as_ref()],
        bump
    )]
    pub escrow: SystemAccount<'info>,

    #[account(mut)]
    pub poster: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimQuest<'info> {
    #[account(mut)]
    pub quest: Account<'info, QuestAccount>,
    pub hunter: Signer<'info>,
}

#[derive(Accounts)]
pub struct SubmitQuest<'info> {
    #[account(mut)]
    pub quest: Account<'info, QuestAccount>,

    #[account(
        init,
        payer = hunter,
        space = SubmissionAccount::LEN,
        seeds = [b"submission", quest.key().as_ref(), hunter.key().as_ref()],
        bump
    )]
    pub submission: Account<'info, SubmissionAccount>,

    #[account(mut)]
    pub hunter: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ResolveQuest<'info> {
    #[account(mut)]
    pub quest: Account<'info, QuestAccount>,

    #[account(mut)]
    pub submission: Account<'info, SubmissionAccount>,

    /// CHECK: escrow PDA
    #[account(mut, seeds = [b"escrow", quest.key().as_ref()], bump)]
    pub escrow: UncheckedAccount<'info>,

    /// CHECK: hunter wallet for SOL transfer
    #[account(mut, address = quest.hunter)]
    pub hunter: UncheckedAccount<'info>,

    /// CHECK: poster wallet for SOL return
    #[account(mut, address = quest.poster)]
    pub poster: UncheckedAccount<'info>,

    // Corvus authority — replace with actual PDA/multisig
    pub corvus: Signer<'info>,
}

#[derive(Accounts)]
pub struct CancelQuest<'info> {
    #[account(mut)]
    pub quest: Account<'info, QuestAccount>,

    /// CHECK: escrow PDA
    #[account(mut, seeds = [b"escrow", quest.key().as_ref()], bump)]
    pub escrow: UncheckedAccount<'info>,

    #[account(mut)]
    pub poster: Signer<'info>,
}

// ── State ─────────────────────────────────────────────────────────────────────

#[account]
pub struct QuestAccount {
    pub poster:      Pubkey,
    pub hunter:      Pubkey,
    pub title:       String,
    pub description: String,
    pub category:    String,
    pub reward:      u64,
    pub deadline:    i64,
    pub status:      QuestStatus,
    pub bump:        u8,
}

impl QuestAccount {
    pub const LEN: usize = 8 + 32 + 32 + 4 + 80 + 4 + 2000 + 4 + 20 + 8 + 8 + 1 + 1;
}

#[account]
pub struct SubmissionAccount {
    pub quest:           Pubkey,
    pub hunter:          Pubkey,
    pub deliverable_cid: String,
    pub notes:           String,
    pub verdict:         Verdict,
    pub verdict_note:    String,
    pub submitted_at:    i64,
    pub bump:            u8,
}

impl SubmissionAccount {
    pub const LEN: usize = 8 + 32 + 32 + 4 + 200 + 4 + 500 + 1 + 4 + 500 + 8 + 1;
}

// ── Enums ─────────────────────────────────────────────────────────────────────

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum QuestStatus {
    Open,
    Claimed,
    Submitted,
    Completed,
    Failed,
    Cancelled,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum Verdict {
    Pending,
    Gold,
    Grave,
}

// ── Events ────────────────────────────────────────────────────────────────────

#[event]
pub struct QuestCreated { pub quest_id: Pubkey, pub poster: Pubkey, pub reward: u64, pub deadline: i64 }

#[event]
pub struct QuestClaimed { pub quest_id: Pubkey, pub hunter: Pubkey }

#[event]
pub struct QuestSubmitted { pub quest_id: Pubkey, pub hunter: Pubkey, pub submission: Pubkey }

#[event]
pub struct QuestResolved { pub quest_id: Pubkey, pub verdict: Verdict }

// ── Errors ────────────────────────────────────────────────────────────────────

#[error_code]
pub enum GogError {
    #[msg("Title must be 80 characters or less")]        TitleTooLong,
    #[msg("Description must be 2000 characters or less")] DescriptionTooLong,
    #[msg("Reward must be greater than 0")]               InvalidReward,
    #[msg("Deadline must be in the future")]              InvalidDeadline,
    #[msg("Quest is not open")]                           QuestNotOpen,
    #[msg("Quest has expired")]                           QuestExpired,
    #[msg("Quest is not in claimed state")]               QuestNotClaimed,
    #[msg("Signer is not the quest hunter")]              NotQuestHunter,
    #[msg("Signer is not the quest poster")]              NotQuestPoster,
    #[msg("Submission already resolved")]                 AlreadyResolved,
    #[msg("Invalid verdict value")]                       InvalidVerdict,
}
