#![allow(dead_code)]

use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{account_info::AccountInfo, instruction::Instruction, system_program},
        InstructionData, ToAccountMetas,
    },
    anchor_spl::{
        associated_token::{get_associated_token_address, ID as ATA_PROGRAM_ID},
        token::ID as TOKEN_PROGRAM_ID,
    },
    litesvm::LiteSVM,
    mpl_core::{
        accounts::BaseCollectionV1,
        fetch_plugin,
        types::{Attributes, PluginType},
        ID as MPL_CORE_ID,
    },
    nft_staking_core::{
        accounts as program_accounts,
        constants::{CONFIG_SEED, REWARDS_SEED, TOTAL_STAKED_KEY, UPDATE_AUTHORITY_SEED},
        instruction as program_ix, ID as PROGRAM_ID,
    },
    solana_clock::Clock,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_transaction::versioned::VersionedTransaction,
};

pub use solana_signer::Signer;

pub const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
pub const POINTS_PER_DAY: u32 = 10_000_000;
pub const FREEZE_DAYS: u8 = 7;
pub const WARP_DAYS: u64 = 8;
// Must match BURN_BONUS_MULTIPLIER in src/instructions/burn.rs.
pub const BURN_BONUS_MULTIPLIER: u64 = 30;

pub struct Accounts {
    pub payer: Keypair,
    pub collection: Keypair,
    pub nft: Keypair,
    pub update_authority: Pubkey,
    pub config: Pubkey,
    pub rewards_mint: Pubkey,
    pub user_rewards_ata: Pubkey,
}

pub struct Fixture {
    pub svm: LiteSVM,
    pub acc: Accounts,
}

pub fn setup() -> Fixture {
    let payer = Keypair::new();
    let collection = Keypair::new();
    let nft = Keypair::new();
    let (update_authority, _) = Pubkey::find_program_address(
        &[UPDATE_AUTHORITY_SEED, collection.pubkey().as_ref()],
        &PROGRAM_ID,
    );
    let (config, _) =
        Pubkey::find_program_address(&[CONFIG_SEED, collection.pubkey().as_ref()], &PROGRAM_ID);
    let (rewards_mint, _) =
        Pubkey::find_program_address(&[REWARDS_SEED, config.as_ref()], &PROGRAM_ID);
    let user_rewards_ata = get_associated_token_address(&payer.pubkey(), &rewards_mint);

    let mut svm = LiteSVM::new();
    svm.add_program(
        PROGRAM_ID,
        include_bytes!(concat!(
            env!("CARGO_TARGET_TMPDIR"),
            "/../deploy/nft_staking_core.so"
        )),
    )
    .expect("add program");
    svm.add_program(MPL_CORE_ID, include_bytes!("../fixtures/mpl_core.so"))
        .expect("add mpl-core");
    svm.airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL).unwrap();

    Fixture {
        svm,
        acc: Accounts {
            payer,
            collection,
            nft,
            update_authority,
            config,
            rewards_mint,
            user_rewards_ata,
        },
    }
}

#[allow(clippy::result_large_err)]
pub fn send(
    svm: &mut LiteSVM,
    signers: &[&Keypair],
    ix: Instruction,
) -> litesvm::types::TransactionResult {
    svm.expire_blockhash();
    let payer = signers[0].pubkey();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    svm.send_transaction(tx)
}

pub fn create_collection_ix(
    acc: &Accounts,
    name: &str,
    uri: &str,
    points_per_day: u32,
    freeze_days: u8,
) -> Instruction {
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &program_ix::CreateCollection {
            name: name.to_string(),
            uri: uri.to_string(),
            points_per_stake: points_per_day,
            freeze_period: freeze_days,
        }
        .data(),
        program_accounts::CreateCollection {
            payer: acc.payer.pubkey(),
            collection: acc.collection.pubkey(),
            update_authority: acc.update_authority,
            config: acc.config,
            rewards_mint: acc.rewards_mint,
            system_program: system_program::ID,
            token_program: TOKEN_PROGRAM_ID,
            mpl_core_program: MPL_CORE_ID,
        }
        .to_account_metas(None),
    )
}

pub fn mint_nft_ix(acc: &Accounts, name: &str, uri: &str) -> Instruction {
    mint_nft_ix_for(acc, &acc.nft, name, uri)
}

pub fn mint_nft_ix_for(acc: &Accounts, nft: &Keypair, name: &str, uri: &str) -> Instruction {
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &program_ix::MintNft {
            name: name.to_string(),
            uri: uri.to_string(),
        }
        .data(),
        program_accounts::Mint {
            user: acc.payer.pubkey(),
            nft: nft.pubkey(),
            collection: acc.collection.pubkey(),
            update_authority: acc.update_authority,
            system_program: system_program::ID,
            mpl_core_program: MPL_CORE_ID,
        }
        .to_account_metas(None),
    )
}

pub fn stake_ix(acc: &Accounts) -> Instruction {
    stake_ix_for(acc, &acc.nft)
}

pub fn stake_ix_for(acc: &Accounts, nft: &Keypair) -> Instruction {
    stake_ix_as(acc, &acc.payer, nft)
}

// Stake as the passed-in user.
pub fn stake_ix_as(acc: &Accounts, user: &Keypair, nft: &Keypair) -> Instruction {
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &program_ix::Stake {}.data(),
        program_accounts::Stake {
            user: user.pubkey(),
            update_authority: acc.update_authority,
            config: acc.config,
            nft: nft.pubkey(),
            collection: acc.collection.pubkey(),
            mpl_core_program: MPL_CORE_ID,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    )
}

pub fn claim_ix(acc: &Accounts) -> Instruction {
    claim_ix_as(acc, &acc.payer)
}

// Claim as the passed-in user (ATA re-derived for them).
pub fn claim_ix_as(acc: &Accounts, user: &Keypair) -> Instruction {
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &program_ix::ClaimRewards {}.data(),
        program_accounts::ClaimRewards {
            user: user.pubkey(),
            update_authority: acc.update_authority,
            config: acc.config,
            rewards_mint: acc.rewards_mint,
            user_rewards_ata: get_associated_token_address(&user.pubkey(), &acc.rewards_mint),
            nft: acc.nft.pubkey(),
            collection: acc.collection.pubkey(),
            mpl_core_program: MPL_CORE_ID,
            system_program: system_program::ID,
            token_program: TOKEN_PROGRAM_ID,
            associated_token_program: ATA_PROGRAM_ID,
        }
        .to_account_metas(None),
    )
}

pub fn unstake_ix(acc: &Accounts) -> Instruction {
    unstake_ix_for(acc, &acc.nft)
}

pub fn unstake_ix_for(acc: &Accounts, nft: &Keypair) -> Instruction {
    unstake_ix_as(acc, &acc.payer, nft)
}

// Unstake as the passed-in user (ATA re-derived for them).
pub fn unstake_ix_as(acc: &Accounts, user: &Keypair, nft: &Keypair) -> Instruction {
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &program_ix::Unstake {}.data(),
        program_accounts::Unstake {
            user: user.pubkey(),
            update_authority: acc.update_authority,
            config: acc.config,
            rewards_mint: acc.rewards_mint,
            user_rewards_ata: get_associated_token_address(&user.pubkey(), &acc.rewards_mint),
            nft: nft.pubkey(),
            collection: acc.collection.pubkey(),
            mpl_core_program: MPL_CORE_ID,
            system_program: system_program::ID,
            token_program: TOKEN_PROGRAM_ID,
            associated_token_program: ATA_PROGRAM_ID,
        }
        .to_account_metas(None),
    )
}

pub fn burn_ix(acc: &Accounts) -> Instruction {
    burn_ix_for(acc, &acc.nft)
}

pub fn burn_ix_for(acc: &Accounts, nft: &Keypair) -> Instruction {
    burn_ix_as(acc, &acc.payer, nft)
}

// Burn as the passed-in user (ATA re-derived for them).
pub fn burn_ix_as(acc: &Accounts, user: &Keypair, nft: &Keypair) -> Instruction {
    Instruction::new_with_bytes(
        PROGRAM_ID,
        &program_ix::BurnStakedNft {}.data(),
        program_accounts::BurnStakedNft {
            user: user.pubkey(),
            update_authority: acc.update_authority,
            config: acc.config,
            rewards_mint: acc.rewards_mint,
            user_rewards_ata: get_associated_token_address(&user.pubkey(), &acc.rewards_mint),
            nft: nft.pubkey(),
            collection: acc.collection.pubkey(),
            mpl_core_program: MPL_CORE_ID,
            system_program: system_program::ID,
            token_program: TOKEN_PROGRAM_ID,
            associated_token_program: ATA_PROGRAM_ID,
        }
        .to_account_metas(None),
    )
}

// Setup plus create-collection (which also initializes the config) plus mint:
// the prelude for any test that acts on a live collection.
pub fn setup_initialized() -> Fixture {
    let mut f = setup();
    let ix = create_collection_ix(
        &f.acc,
        "Test Collection",
        "https://example.com/collection",
        POINTS_PER_DAY,
        FREEZE_DAYS,
    );
    send(&mut f.svm, &[&f.acc.payer, &f.acc.collection], ix).expect("create should succeed");
    let ix = mint_nft_ix(&f.acc, "Test NFT", "https://example.com/nft");
    send(&mut f.svm, &[&f.acc.payer, &f.acc.nft], ix).expect("mint should succeed");
    f
}

pub fn do_stake(f: &mut Fixture) {
    let ix = stake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("stake should succeed");
}

// ~400ms per slot: move the on-chain clock forward by `days`.
pub fn warp_days(svm: &mut LiteSVM, days: u64) {
    let mut clock = svm.get_sysvar::<Clock>();
    clock.slot += days * 86_400 * 1_000 / 400;
    clock.unix_timestamp += (days * 86_400) as i64;
    svm.set_sysvar(&clock);
}

// Raw SPL TokenAccount layout: amount is u64 at bytes 64..72.
pub fn rewards_balance(svm: &LiteSVM, ata: &Pubkey) -> u64 {
    let acc = svm.get_account(ata).expect("rewards ata missing");
    u64::from_le_bytes(acc.data[64..72].try_into().unwrap())
}

// Raw Config layout: 8-byte discriminator, u32 points, u8 freeze, u8 x2 bumps.
pub fn config_values(svm: &LiteSVM, config: &Pubkey) -> Option<(u32, u8)> {
    let acc = svm.get_account(config)?;
    let data = &acc.data;
    if data.len() < 13 {
        return None;
    }
    let points = u32::from_le_bytes(data[8..12].try_into().ok()?);
    Some((points, data[12]))
}

// Read the collection's total_staked counter (None if never written).
pub fn collection_staked_count(svm: &LiteSVM, collection: &Pubkey) -> Option<u64> {
    let acc = svm.get_account(collection)?;
    let mut lamports = acc.lamports;
    let mut data = acc.data.clone();
    let info = AccountInfo::new(
        collection,
        false,
        false,
        &mut lamports,
        &mut data,
        &acc.owner,
        false,
        acc.rent_epoch,
    );
    let (_, attributes, _) =
        fetch_plugin::<BaseCollectionV1, Attributes>(&info, PluginType::Attributes).ok()?;
    attributes
        .attribute_list
        .iter()
        .find(|a| a.key == TOTAL_STAKED_KEY)?
        .value
        .parse()
        .ok()
}
