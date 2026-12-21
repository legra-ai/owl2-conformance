//! Harness infrastructure failures. Codec failures on test inputs are
//! outcomes, not harness errors.

use std::io;
use std::path::{Path, PathBuf};

use iri_rfc3987::IriParseError;

/// A failure that stops the harness itself.
#[derive(Debug, thiserror::Error)]
pub(crate) enum HarnessError {
    #[error("cannot read {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("invalid harness IRI {iri}: {source}")]
    Iri { iri: String, source: IriParseError },
    #[error("cannot read the test-case manifest: {0}")]
    Manifest(#[from] rdf_xml_codec::Error),
    #[error("usage: owl2-conformance {0}")]
    Usage(&'static str),
    #[error("unknown option {0} (see --help)")]
    UnknownOption(String),
    #[error(
        "this binary was built without the `bench` feature; \
         install it with: cargo install owl2-conformance --features bench"
    )]
    #[cfg_attr(
        feature = "bench",
        expect(dead_code, reason = "only a build without bench refuses")
    )]
    BenchNotBuilt,
    #[error("cannot write the report: {0}")]
    Report(io::Error),
    #[error("the membership scan refused the harness's closure stream: {0}")]
    Membership(String),
}

impl HarnessError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self + '_ {
        move |source| Self::Io {
            path: path.to_owned(),
            source,
        }
    }
}

impl From<(IriParseError, String)> for HarnessError {
    fn from((source, iri): (IriParseError, String)) -> Self {
        Self::Iri { iri, source }
    }
}
