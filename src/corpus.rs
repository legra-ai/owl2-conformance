//! Where the harness reads the test-case manifest from.
//!
//! The default is W3C's archive of the approved OWL 2 test cases, compiled
//! into the binary byte for byte (`corpus/owl2-testcases-all.rdf`; see
//! `SOURCE.md`), so an installed binary needs no file beside it. The bytes
//! stay in the binary's read-only image, where the operating system pages
//! them in as the streaming reader advances; nothing copies them.

use std::path::PathBuf;

/// W3C's archive of the approved OWL 2 test cases, unmodified.
const EMBEDDED: &[u8] = include_bytes!("../corpus/owl2-testcases-all.rdf");

/// The notice the W3C document licence requires on every copy.
const NOTICE: &str = include_str!("../corpus/LICENSE");

/// The manifest a run reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum ManifestSource {
    /// The W3C archive compiled into the binary.
    #[default]
    Embedded,
    /// A manifest file in the OWL 2 test-case format.
    File(PathBuf),
}

impl ManifestSource {
    /// The bytes of the embedded W3C archive.
    pub(crate) const fn embedded() -> &'static [u8] {
        EMBEDDED
    }

    /// The copyright and licence notice of the embedded W3C archive.
    pub(crate) const fn notice() -> &'static str {
        NOTICE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;

    #[tokio::test]
    async fn the_embedded_archive_holds_the_approved_cases() {
        let manifest = Manifest::load(&ManifestSource::Embedded)
            .await
            .expect("the embedded manifest loads");
        assert_eq!(manifest.approved().count(), 355);
    }

    #[test]
    fn the_notice_names_the_original_and_its_licence() {
        let notice = ManifestSource::notice();
        assert!(notice.contains("https://www.w3.org/2009/11/owl-test/approved/all.rdf"));
        assert!(notice.contains("https://www.w3.org/copyright/document-license-2023/"));
        assert!(notice.contains("World Wide Web Consortium"));
    }
}
