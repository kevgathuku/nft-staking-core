mod common;

use common::*;
use solana_keypair::Keypair;

// Counter tracks simultaneous stakes across NFTs: 1 -> 2 -> 1 -> 0.
#[test]
fn test_collection_stats_two_nfts() {
    let mut f = setup_initialized();
    do_stake(&mut f);
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(1)
    );

    let nft2 = Keypair::new();
    let ix = mint_nft_ix_for(&f.acc, &nft2, "Second NFT", "https://example.com/nft2");
    send(&mut f.svm, &[&f.acc.payer, &nft2], ix).expect("second mint should succeed");
    let ix = stake_ix_for(&f.acc, &nft2);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("second stake should succeed");
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(2)
    );

    warp_days(&mut f.svm, WARP_DAYS);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("first unstake should succeed");
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(1)
    );

    let ix = unstake_ix_for(&f.acc, &nft2);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("second unstake should succeed");
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(0)
    );
}

// Unstake and burn both decrement: stake two, unstake one, burn one -> 0.
#[test]
fn test_collection_stats_burn_decrements() {
    let mut f = setup_initialized();
    do_stake(&mut f);

    let nft2 = Keypair::new();
    let ix = mint_nft_ix_for(&f.acc, &nft2, "Second NFT", "https://example.com/nft2");
    send(&mut f.svm, &[&f.acc.payer, &nft2], ix).expect("second mint should succeed");
    let ix = stake_ix_for(&f.acc, &nft2);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("second stake should succeed");
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(2)
    );

    warp_days(&mut f.svm, WARP_DAYS);
    let ix = unstake_ix(&f.acc);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("unstake should succeed");
    let ix = burn_ix_for(&f.acc, &nft2);
    send(&mut f.svm, &[&f.acc.payer], ix).expect("burn should succeed");
    assert_eq!(
        collection_staked_count(&f.svm, &f.acc.collection.pubkey()),
        Some(0)
    );
}
