"""Check that the documentation links to site pages and that every URL is a link."""

from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
PAGES = [*sorted(ROOT.glob("*.md")), *sorted((ROOT / "docs").rglob("*.md"))]
REPOSITORY_FILE = re.compile(r"https://github\.com/legra-ai/owl2-conformance/(?:blob|tree|raw)/\S*")
LINKED = re.compile(r"<https?://[^>\s]+>|\]\(https?://[^)\s]+\)")
CODE = re.compile(r"```.*?```|`[^`\n]*`", re.DOTALL)
FORMATS = {
    "n-triples-n-quads": "line",
    "turtle-trig": "turtle",
    "rdf-xml": "rdfxml",
    "json-ld": "jsonld",
    "rdfa": "rdfa",
    "owl-functional": "functional",
    "owl-xml": "owlxml",
    "owl-manchester": "manchester",
    "owl-json": "owljson",
    "owl-rdf-mapping": "mapping",
    "owl-profiles": "profile",
}


class DocumentationTests(unittest.TestCase):
    def test_no_page_links_to_a_repository_file_on_github(self):
        for path in PAGES:
            found = REPOSITORY_FILE.findall(path.read_text())
            self.assertEqual(found, [], f"{path.relative_to(ROOT)} links to GitHub files")

    def test_every_url_in_the_comparison_is_a_link(self):
        for path in sorted((ROOT / "docs/competitors").glob("*.md")):
            text = path.read_text().split("---\n", 2)[2]
            bare = re.findall(r"https?://\S+", LINKED.sub("", CODE.sub("", text)))
            self.assertEqual(bare, [], f"{path.name} has URLs that are not links")

    def test_every_format_page_holds_its_generated_table(self):
        for page, marker in FORMATS.items():
            text = (ROOT / f"docs/competitors/{page}.md").read_text()
            for tag in (f"<!-- compliance:{marker} -->", f"<!-- /compliance:{marker} -->"):
                self.assertEqual(text.count(tag), 1, f"{page}.md: {tag}")

    def test_relative_links_name_existing_files(self):
        for path in PAGES:
            for target in re.findall(r"\]\(([^)#:\s]+)(?:#[^)]*)?\)", path.read_text()):
                self.assertTrue((path.parent / target).exists(), f"{path.name}: {target}")


if __name__ == "__main__":
    unittest.main()
