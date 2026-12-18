//! An exact in-memory index for `JsonLdWriter::write_indexed_dataset`, so the
//! harness can score our indexed writer next to the streaming one.

use std::convert::Infallible;

use rdf_jsonld_codec::{IndexedCursor, IndexedDataset, Scan};
use rdf_structural_model::{DatasetItem, Quad};

/// The distinct quads of one fixture, scanned linearly.
pub struct FixtureIndex(Vec<DatasetItem>);

impl FixtureIndex {
    /// Indexes `quads`, dropping duplicates (a dataset is a set).
    pub fn new(quads: impl IntoIterator<Item = Quad>) -> Self {
        let mut items = Vec::new();
        for quad in quads {
            let item = DatasetItem::Quad(quad);
            if !items.contains(&item) {
                items.push(item);
            }
        }
        Self(items)
    }
}

/// The items of one scan pattern, in fixture order.
pub struct FixtureCursor<'a> {
    items: std::slice::Iter<'a, DatasetItem>,
    scan: Scan,
}

impl IndexedCursor for FixtureCursor<'_> {
    type Error = Infallible;

    async fn next(&mut self) -> Result<Option<DatasetItem>, Self::Error> {
        Ok(self.items.find(|item| self.scan.matches(item)).cloned())
    }
}

impl IndexedDataset for FixtureIndex {
    type Error = Infallible;
    type Cursor<'a> = FixtureCursor<'a>;

    async fn scan(&self, scan: Scan) -> Result<Self::Cursor<'_>, Self::Error> {
        Ok(FixtureCursor {
            items: self.0.iter(),
            scan,
        })
    }
}
