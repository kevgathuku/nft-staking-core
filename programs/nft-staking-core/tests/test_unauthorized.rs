mod common;

use common::*;
use solana_keypair::Keypair;

// A stranger must not be able to stake someone else's NFT.
#[test]
fn test_stake_as_stranger_fails() {
    let mut f = setup_initialized();
    let intruder = Keypair::new();
    f.svm.airdrop(&intruder.pubkey(), LAMPORTS_PER_SOL).unwrap();
    let ix = stake_ix_as(&f.acc, &intruder, &f.acc.nft);
    let err = send(&mut f.svm, &[&intruder], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("InvalidOwner"),
        "expected InvalidOwner, got: {err_str}"
    );
}

// A stranger must not be able to unstake someone else's NFT.
#[test]
fn test_unstake_as_stranger_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    let intruder = Keypair::new();
    f.svm.airdrop(&intruder.pubkey(), LAMPORTS_PER_SOL).unwrap();
    let ix = unstake_ix_as(&f.acc, &intruder, &f.acc.nft);
    let err = send(&mut f.svm, &[&intruder], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("InvalidOwner"),
        "expected InvalidOwner, got: {err_str}"
    );
}

// A stranger must not be able to claim someone else's rewards.
#[test]
fn test_claim_as_stranger_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    let intruder = Keypair::new();
    f.svm.airdrop(&intruder.pubkey(), LAMPORTS_PER_SOL).unwrap();
    let ix = claim_ix_as(&f.acc, &intruder);
    let err = send(&mut f.svm, &[&intruder], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("InvalidOwner"),
        "expected InvalidOwner, got: {err_str}"
    );
}

// A stranger must not be able to burn someone else's NFT.
#[test]
fn test_burn_as_stranger_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    let intruder = Keypair::new();
    f.svm.airdrop(&intruder.pubkey(), LAMPORTS_PER_SOL).unwrap();
    let ix = burn_ix_as(&f.acc, &intruder, &f.acc.nft);
    let err = send(&mut f.svm, &[&intruder], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("InvalidOwner"),
        "expected InvalidOwner, got: {err_str}"
    );
}
