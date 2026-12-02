mod common;

use common::*;

#[test]
fn test_stake() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    assert!(
        f.svm.get_account(&f.acc.nft.pubkey()).is_some(),
        "nft account should still exist after staking"
    );
}

// Staking an already-staked NFT must fail.
#[test]
fn test_double_stake_fails() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    let ix = stake_ix(&f.acc);
    let err = send(&mut f.svm, &[&f.acc.payer], ix).unwrap_err();
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("AlreadyStaked"),
        "expected AlreadyStaked, got: {err_str}"
    );
}
