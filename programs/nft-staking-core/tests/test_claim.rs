mod common;

use common::*;

// Claim twice with an 8-day gap: 80M + 80M. Still staked afterwards,
// so unstake (8 more days) pays the third period: 240M total.
#[test]
fn test_claim_twice_then_unstake() {
    let mut f = setup_initialized();
    do_stake(&mut f);

    warp_days(&mut f.svm, WARP_DAYS);
    let ix = claim_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("first claim should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        WARP_DAYS * POINTS_PER_DAY as u64
    );

    // Nothing accrued since the last claim.
    let ix = claim_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("NoRewardsToClaim"),
        "expected NoRewardsToClaim, got: {err_str}"
    );

    warp_days(&mut f.svm, WARP_DAYS);
    let ix = claim_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("second claim should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        2 * WARP_DAYS * POINTS_PER_DAY as u64
    );

    // Still staked and frozen: unstake works and pays the third period.
    warp_days(&mut f.svm, WARP_DAYS);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("unstake should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        3 * WARP_DAYS * POINTS_PER_DAY as u64
    );
}

// Claiming an NFT that was never staked must fail.
#[test]
fn test_claim_unstaked_fails() {
    let mut f = setup_initialized();
    let ix = claim_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("NotStaked"),
        "expected NotStaked, got: {err_str}"
    );
}

// Claim carries no freeze lock: a single full day already pays out.
#[test]
fn test_claim_before_freeze_succeeds() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    warp_days(&mut f.svm, 1);
    let ix = claim_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("claim after one day should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        POINTS_PER_DAY as u64
    );
}
