//! The one document-loader behaviour every implementation gets: the W3C test base IRI
//! maps to the local fixture directory, and every other IRI is refused.

use std::path::{Component, Path, PathBuf};

/// Serves fixture documents under the manifest base IRI from a local directory.
#[derive(Clone, Debug)]
pub struct Documents {
    base: String,
    root: PathBuf,
}

impl Documents {
    /// Maps `base` (the manifest `baseIri`) onto the fixture directory `root`.
    pub fn new(base: &str, root: &Path) -> Self {
        Self {
            base: base.to_owned(),
            root: root.to_owned(),
        }
    }

    /// The manifest base IRI.
    pub fn base(&self) -> &str {
        &self.base
    }

    /// The fixture directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The local path of `iri`, if it lies under the base and stays inside the directory.
    pub fn path(&self, iri: &str) -> Option<PathBuf> {
        let relative = iri.strip_prefix(&self.base)?;
        let relative = relative.split(['#', '?']).next()?;
        let relative = Path::new(relative);
        if relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            Some(self.root.join(relative))
        } else {
            None
        }
    }

    /// The bytes of the document at `iri`.
    pub fn load(&self, iri: &str) -> Result<Vec<u8>, String> {
        let path = self
            .path(iri)
            .ok_or_else(|| format!("cannot dereference <{iri}>"))?;
        std::fs::read(&path).map_err(|e| format!("<{iri}>: {e}"))
    }
}
