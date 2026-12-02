mod common;

use common::*;

// Burning a staked NFT pays the flat bonus and destroys the asset.
#[test]
fn test_burn_staked_nft() {
    let mut f = setup_initialized();
    do_stake(&mut f);

    warp_days(&mut f.svm, WARP_DAYS);
    let ix = burn_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("burn should succeed");
    assert_eq!(
        rewards_balance(&f.svm, &f.acc.user_rewards_ata),
        POINTS_PER_DAY as u64 * BURN_BONUS_MULTIPLIER
    );
    // Burn guts the asset data but leaves a 1-byte tombstone (mpl-core 0.11),
    // so assert on that instead of account closure.
    let nft_after_burn = f.svm.get_account(&f.acc.nft.pubkey());
    assert!(
        nft_after_burn.map(|a| a.data.len()) == Some(1),
        "burned NFT data should be gutted"
    );

    // The burned NFT is dead: re-staking it must fail.
    let ix = stake_ix(&f.acc);
    assert!(
        send(&mut f.svm, &[&f.acc.payer], ix).is_err(),
        "re-staking a burned NFT should fail"
    );
}

#[test]
fn test_burn_before_freeze_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    let ix = burn_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("FreezePeriodNotElapsed"),
        "expected FreezePeriodNotElapsed, got: {err_str}"
    );
}

#[test]
fn test_burn_unstaked_fails() {
    let mut f = setup_initialized();
    let ix = burn_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("NotStaked"),
        "expected NotStaked, got: {err_str}"
    );
}
