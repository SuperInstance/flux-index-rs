use flux_index::*;

#[test]
fn adding_an_id_again_replaces_the_document() {
    let mut i = InvertedIndex::new();
    i.add(Document::new(1, "old words"));
    i.add(Document::new(1, "new words"));
    assert_eq!(i.len(), 1);
    assert_eq!(i.get_postings("words"), Some(&[(1, 1)][..]));
    assert_eq!(i.get_postings("old"), None);
}

#[test]
fn equal_scores_come_in_id_order() {
    for _ in 0..50 {
        let mut i = InvertedIndex::new();
        for id in (0..8).rev() {
            i.add(Document::new(id, "same text"));
        }
        let ids: Vec<u64> = i.search("same", 8).iter().map(|r| r.0).collect();
        assert_eq!(ids, (0..8).collect::<Vec<_>>());
    }
}
