mod common;

use common::*;

#[test]
fn test_create_collection() {
    let mut f = setup();
    let ix = create_collection_ix(
        &f.acc,
        "Test Collection",
        "https://example.com/collection",
        POINTS_PER_DAY,
        FREEZE_DAYS,
    );
    send(&mut f.svm, &[&f.acc.payer, &f.acc.collection], ix)
        .expect("create collection should succeed");
    assert!(
        f.svm.get_account(&f.acc.collection.pubkey()).is_some(),
        "collection account should exist"
    );
    assert!(
        f.svm.get_account(&f.acc.config).is_some(),
        "config account should exist"
    );
    assert!(
        f.svm.get_account(&f.acc.rewards_mint).is_some(),
        "rewards mint should exist"
    );
    assert_eq!(
        config_values(&f.svm, &f.acc.config),
        Some((POINTS_PER_DAY, FREEZE_DAYS)),
        "config should hold the creator's values"
    );
}
