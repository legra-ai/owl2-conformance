//! The host-language wrappers of the RDFa Test Suite renderer, as the codec's own tests reproduce them.

use regex::Regex;
use serde_json::Value;

const VERSION: &str = "http://rdfa.info/test-suite/test-cases/rdfa1.1";

/// One host language of the pinned RDFa suite.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Host {
    /// Generic XML (the bare `<root>` wrapper).
    Xml,
    /// HTML5 served as `text/html`.
    Html5,
    /// XHTML5 served as XML.
    Xhtml5,
    /// XHTML 1.x with the `XHTML+RDFa 1.1` DOCTYPE.
    Xhtml1,
}

impl Host {
    /// The hosts that have a manifest of their own, in column order.
    pub const MANIFEST: [Self; 4] = [Self::Xml, Self::Html5, Self::Xhtml5, Self::Xhtml1];

    /// The `rdfatest:hostLanguage` value and the folder of the suite site.
    pub fn name(self) -> &'static str {
        match self {
            Self::Xml => "xml",
            Self::Html5 => "html5",
            Self::Xhtml5 => "xhtml5",
            Self::Xhtml1 => "xhtml1",
        }
    }

    /// The column title.
    pub fn title(self) -> &'static str {
        match self {
            Self::Xml => "XML+RDFa 1.1",
            Self::Html5 => "HTML5+RDFa 1.1",
            Self::Xhtml5 => "XHTML5+RDFa 1.1",
            Self::Xhtml1 => "XHTML1+RDFa 1.1",
        }
    }

    /// The file suffix of the rendered documents.
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Xml => "xml",
            Self::Html5 => "html",
            Self::Xhtml5 | Self::Xhtml1 => "xhtml",
        }
    }

    /// The folder the cases are published under; it is also the base of every case.
    pub fn path(self) -> String {
        format!("{VERSION}/{}", self.name())
    }

    /// The document IRI of one case.
    pub fn case_base(self, id: &str) -> String {
        format!("{}/{id}.{}", self.path(), self.suffix())
    }

    /// Rewrites the `NNNN.xhtml` references and the `$TCPATH` placeholder.
    pub fn render_paths(self, source: &str) -> String {
        let rewrite = Regex::new(r"([0-9]{4})\.xhtml").expect("static pattern");
        rewrite
            .replace_all(source, format!("${{1}}.{}", self.suffix()))
            .replace("$TCPATH", &self.path())
    }

    /// The `get_test_content` wrapper of the pinned suite renderer.
    pub fn render(self, markup: &str) -> Result<String, String> {
        let mut header = Vec::new();
        let mut mappings = String::new();
        let mut body = String::new();
        let mut found_head = false;
        let mut in_json = false;
        for line in markup.split_inclusive('\n') {
            if line.contains("<head") {
                found_head = true;
            } else if line.contains('{') {
                in_json = true;
            }
            if found_head {
                body.push_str(line);
            } else {
                found_head = line.contains("http://www.w3.org/2000/svg");
                if in_json {
                    mappings.push_str(line.trim());
                    in_json = !line.contains('}');
                } else {
                    header.push(line.trim());
                }
            }
        }
        let header = header.join("\n");
        let mut attributes = if header.is_empty() {
            String::new()
        } else {
            format!(" {header}")
        };
        if !mappings.is_empty() {
            let mappings: Value =
                serde_json::from_str(&mappings).map_err(|error| error.to_string())?;
            let object = mappings
                .as_object()
                .ok_or("prefix mappings are not an object")?;
            let pairs: Vec<String> = object
                .iter()
                .map(|(prefix, iri)| format!("{prefix}: {}", iri.as_str().unwrap_or_default()))
                .collect();
            attributes = format!(" prefix=\"{}\"{attributes}", pairs.join(" "));
        }
        let body = self.render_paths(&body);
        let (open, close) = match self {
            Self::Xml => (
                format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<root{attributes}>\n"),
                "</root>",
            ),
            Self::Html5 => (format!("<!DOCTYPE html>\n<html{attributes}>\n"), "</html>"),
            Self::Xhtml5 => (
                format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n\
                     <html xmlns=\"http://www.w3.org/1999/xhtml\"{attributes}>\n"
                ),
                "</html>",
            ),
            Self::Xhtml1 => (
                format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html PUBLIC \
                     \"-//W3C//DTD XHTML+RDFa 1.1//EN\" \
                     \"http://www.w3.org/MarkUp/DTD/xhtml-rdfa-2.dtd\">\n\
                     <html xmlns=\"http://www.w3.org/1999/xhtml\" \
                     version=\"XHTML+RDFa 1.1\"{attributes}>\n"
                ),
                "</html>",
            ),
        };
        Ok(format!("{open}{body}{close}"))
    }
}
