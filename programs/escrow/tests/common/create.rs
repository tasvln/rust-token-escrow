use anchor_lang::prelude::Clock;
// solana_sdk::clock::Clock -> swap incase there's an error
use anchor_lang::system_program;
use anchor_litesvm::{
    AnchorContext, AnchorLiteSVM, AssertionHelpers, Keypair, Pubkey, Signer, TestHelpers,
};
use escrow::{Escrow, EscrowMode, EscrowState, ESCROW_SEED, MAX_FEE_BPS, VAULT_SEED};
use litesvm_utils::TransactionResult;

// The fake network's "current time" at the start of every test (Jan 2027).
pub const NOW: i64 = 1_800_000_000;
pub const DAY: i64 = 86_400;

// Setup an account
pub struct Setup {
    pub ctx: AnchorContext,
    pub creator: Keypair,
    pub mint: Pubkey,
}

// set the fake network's clock to this unix time.
pub fn warp_to(s: &mut Setup, unix_timestamp: i64) {
    let mut clock = s.ctx.svm.get_sysvar::<Clock>();
    clock.unix_timestamp = unix_timestamp;
    s.ctx.svm.set_sysvar::<Clock>(&clock);
}

pub fn setup() -> Setup {
    // create a fake network and "deploy" our program at its address
    let mut ctx = AnchorLiteSVM::build_with_program(
        escrow::ID,
        include_bytes!("../../../../target/deploy/escrow.so"),
    );
    // make a new wallet with 10 SOL -> lamport vars
    let creator = ctx.svm.create_funded_account(10_000_000_000).unwrap();

    // make a fake token (like USDC, 6 decimals) with the creator as its mint authority
    let mint = ctx.svm.create_token_mint(&creator, 6).unwrap().pubkey();
    let mut s = Setup { ctx, creator, mint };
    warp_to(&mut s, NOW);

    s
}

// Terms of the Test Escrow (One Escrow)
pub struct Terms {
    pub escrow_id: u64,
    pub referee: Keypair,
    pub fee_recipient: Keypair,
    pub fee_bps: u16,
    pub deposit_deadline: i64,
    pub settle_deadline: i64,
    pub mode: EscrowMode,
}

impl Terms {
    pub fn valid() -> Self {
        Terms {
            escrow_id: 1,
            referee: Keypair::new(),
            fee_recipient: Keypair::new(),
            fee_bps: 250,
            deposit_deadline: NOW + DAY,
            settle_deadline: NOW + 7 * DAY,
            mode: EscrowMode::Pool,
        }
    }
}

// create the escrow address
pub fn escrow_address(s: &Setup, escrow_id: u64) -> Pubkey {
    // compute the address, using ESCROW_SEED constant as the program
    s.ctx.svm.get_pda(
        &[
            ESCROW_SEED,
            s.creator.pubkey().as_ref(),
            &escrow_id.to_le_bytes(),
        ],
        &escrow::ID,
    )
}

// create the vault address
pub fn vault_address(s: &Setup, escrow: &Pubkey) -> Pubkey {
    // compute the address, using the VAULT_SEED constant as the program
    s.ctx
        .svm
        .get_pda(&[VAULT_SEED, escrow.as_ref()], &escrow::ID)
}

// create the escrow
pub fn create_escrow(s: &mut Setup, t: &Terms) -> TransactionResult {
    let escrow = escrow_address(s, t.escrow_id);
    let vault = vault_address(s, &escrow);

    // the instruction
    let ix = s
        .ctx
        .program()
        .accounts(escrow::accounts::Create {
            creator: s.creator.pubkey(),
            mint: s.mint,
            escrow,
            vault,
            system_program: system_program::ID,
            token_program: anchor_spl::token::ID,
        })
        .args(escrow::instruction::Create {
            escrow_id: t.escrow_id,
            referee: t.referee.pubkey(),
            fee_recipient: t.fee_recipient.pubkey(),
            fee_bps: t.fee_bps,
            deposit_deadline: t.deposit_deadline,
            settle_deadline: t.settle_deadline,
            mode: t.mode,
        })
        .instruction()
        .unwrap();

    // send the instruction as a transaction signed by the creator.
    // returns a result
    s.ctx.execute_instruction(ix, &[&s.creator]).unwrap()
}

// Give a wallet SOL for fees and rent. Expiring the blockhash afterwards stops LiteSVM
// from treating two identical airdrops (or transactions) as duplicates.
pub fn fund(s: &mut Setup, who: &Pubkey, lamports: u64) {
    s.ctx.airdrop(who, lamports).unwrap();
    s.ctx.svm.expire_blockhash();
}
