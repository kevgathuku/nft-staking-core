mod common;

use common::*;

// 8 days staked at 10M points/day = 80M reward tokens (6 decimals).
#[test]
fn test_unstake() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    warp_days(&mut f.svm, WARP_DAYS);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("unstake should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        WARP_DAYS * POINTS_PER_DAY as u64
    );
}

// Unstaking an NFT that was never staked must fail.
#[test]
fn test_unstake_unstaked_fails() {
    let mut f = setup_initialized();
    let ix = unstake_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("NotStaked"),
        "expected NotStaked, got: {err_str}"
    );
}

// Unstake, then stake and unstake again: the re-stake rewrite path pays out
// a second full period, and the counter returns to zero.
#[test]
fn test_restake_after_unstake() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    warp_days(&mut f.svm, WARP_DAYS);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("first unstake should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        WARP_DAYS * POINTS_PER_DAY as u64
    );
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(0)
    );

    do_stake(&mut f);
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(1)
    );
    warp_days(&mut f.svm, WARP_DAYS);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("second unstake should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        2 * WARP_DAYS * POINTS_PER_DAY as u64
    );
}
