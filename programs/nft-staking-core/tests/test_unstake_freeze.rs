mod common;

use common::*;

// Unstaking before the 7-day freeze elapses must fail.
#[test]
fn test_unstake_before_freeze_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    let ix = unstake_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("FreezePeriodNotElapsed"),
        "expected FreezePeriodNotElapsed, got: {err_str}"
    );
}

// Exactly the freeze period must already unlock unstaking.
#[test]
fn test_unstake_at_freeze_boundary_succeeds() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    warp_days(&mut f.svm, FREEZE_DAYS as u64);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix)
        .expect("unstake at exactly the freeze period should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        FREEZE_DAYS as u64 * POINTS_PER_DAY as u64
    );
}

// One day short of the freeze period must still fail.
#[test]
fn test_unstake_one_day_short_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    warp_days(&mut f.svm, FREEZE_DAYS as u64 - 1);
    let ix = unstake_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("FreezePeriodNotElapsed"),
        "expected FreezePeriodNotElapsed, got: {err_str}"
    );
}
