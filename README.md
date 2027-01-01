# flux-index-rs

Inverted index for fast text search with TF-IDF scoring, cosine similarity ranking, and prefix autocomplete.

## What This Gives You

- **Inverted index** — Posting lists for O(1) term lookup
- **TF-IDF scoring** — Term frequency × inverse document frequency ranking
- **Cosine similarity** — Vector-space ranking for query relevance
- **Prefix search** — Autocomplete-style prefix matching
- **Word overlap** — count how many query words a document contains (exact words; no typo tolerance)
- **Zero dependencies** — Pure Rust, `std` + `HashMap` only

## Quick Start

```rust
use flux_index::{InvertedIndex, Document};

let mut idx = InvertedIndex::new();
idx.add(Document::new(1, "the quick brown fox"));
idx.add(Document::new(2, "the lazy brown dog"));
idx.add(Document::new(3, "a quick red fox"));

// TF-IDF search with cosine similarity ranking
let results = idx.search("quick fox", 10);
for (id, score) in &results {
    println!("doc {id} score: {score:.4}");
}

// Prefix autocomplete over indexed words
let mut suggestions = idx.prefix_search("bro");
suggestions.sort();
assert_eq!(suggestions, ["brown"]);

// How many query words document 1 contains
assert_eq!(idx.fuzzy_match("quick dog", 1), 1);
```

## API Reference

### `InvertedIndex`

| Method | Description |
|--------|-------------|
| `new()` | Create empty index |
| `add(document)` | Index a document; the same id again replaces it |
| `remove(id)` | Remove a document |
| `search(query, limit)` | `(id, score)` pairs, best first |
| `prefix_search(prefix)` | Indexed words with that prefix |
| `fuzzy_match(query, id)` | Count of query words found in the document (exact match) |

### `Document`

```rust
use flux_index::Document;

let doc = Document::new(7, "text content");
assert_eq!(doc.tokens, ["text", "content"]);
```

## How It Fits

- **[caching-service-rs](https://github.com/SuperInstance/caching-service-rs)** — Cache frequent search results for sub-millisecond latency
- **[cocapn-health-rs](https://github.com/SuperInstance/cocapn-health-rs)** — Search service logs and health reports
- **[constraint-dsl](https://github.com/SuperInstance/constraint-dsl)** — Index constraint definitions for pipeline lookup
- **[flux-genome](https://github.com/SuperInstance/flux-genome)** — Search musical tradition genomes by feature similarity

## Testing

```bash
cargo test
```

## Installation

```toml
[dependencies]
flux-index = { git = "https://github.com/SuperInstance/flux-index-rs" }
```

```bash
git clone https://github.com/SuperInstance/flux-index-rs.git
cd flux-index-rs
cargo build
```

## License

MIT

Part of the [SuperInstance OpenConstruct](https://github.com/SuperInstance) ecosystem.
