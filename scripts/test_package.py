"""Test the distributable crate exactly as Cargo packages it.

The package must build on its own, without this repository around it, and
the binary built from it must write the committed report from the test cases
compiled into it.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parent.parent
NOTES = "${{ runner.temp }}/CHANGELOG_RELEASE.md"
CORPUS = "corpus/owl2-testcases-all.rdf"
# What an installer needs: the sources, the unmodified W3C test cases with
# their notice, both licences and the pages the README links to.
REQUIRED = {
    "Cargo.toml", "Cargo.lock", "README.md", "REPORT.md", "ERRATA.md", "SOURCE.md",
    "LICENSE", "corpus/LICENSE", CORPUS, "src/main.rs",
}
# crates.io refuses a package above 10 MiB.
MAX_CRATE_BYTES = 10 * 1024 * 1024


def run(*arguments: str, cwd: Path, env: dict[str, str] | None = None) -> None:
    subprocess.run(arguments, cwd=cwd, env=env, check=True)


def check_release_policy() -> None:
    package = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]
    if package.get("publish", True) is not True:
        raise RuntimeError("the crate must be publishable")
    if package["version"] == "0.0.0":
        raise RuntimeError("the unpublished scaffold version must not be released")
    workflow = (ROOT / ".github/workflows/ci.yml").read_text()
    # Generated release notes must live outside the checkout that Cargo packages.
    for field in ("output-file", "body_path"):
        if f"{field}: {NOTES}" not in workflow:
            raise RuntimeError(f"release notes {field} must point outside the Cargo package")
    if f"crate: {package['name']}" not in workflow:
        raise RuntimeError("the publisher must publish this crate")
    pin = hashlib.sha256((ROOT / CORPUS).read_bytes()).hexdigest()
    for page in (".github/workflows/ci.yml", "SOURCE.md"):
        if pin not in (ROOT / page).read_text():
            raise RuntimeError(f"{page} does not state the SHA-256 of {CORPUS}")


def check_registry_dependencies(metadata: dict) -> None:
    package, = metadata["packages"]
    for dependency in package["dependencies"]:
        if dependency.get("path") or not str(dependency.get("source", "")).startswith("registry+"):
            raise RuntimeError(f"{dependency['name']} is not a crates.io dependency")
        if dependency["name"] == "horned-owl" and dependency["kind"] is None \
                and not dependency["optional"]:
            raise RuntimeError("horned-owl must stay behind the bench feature")


def main() -> None:
    check_release_policy()
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
        cwd=ROOT,
    ))
    check_registry_dependencies(metadata)
    package, = metadata["packages"]
    name = f"{package['name']}-{package['version']}"
    env = os.environ.copy()
    env["RUSTUP_TOOLCHAIN"] = tomllib.loads(
        (ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    with tempfile.TemporaryDirectory(prefix="crate-package-") as temporary:
        directory = Path(temporary)
        run("cargo", "package", "--locked", "--no-verify", "--allow-dirty",
            "--target-dir", str(directory / "pkg"), cwd=ROOT, env=env)
        crate = directory / "pkg" / "package" / f"{name}.crate"
        if crate.stat().st_size > MAX_CRATE_BYTES:
            raise RuntimeError(f"the package is {crate.stat().st_size} bytes: above 10 MiB")
        with tarfile.open(crate) as bundle:
            names = set(bundle.getnames())
            missing = {f"{name}/{path}" for path in REQUIRED} - names
            if missing:
                raise RuntimeError(f"package omits: {sorted(missing)}")
            unwanted = sorted(n for n in names if n.startswith((f"{name}/tests/", f"{name}/docs/")))
            if unwanted:
                raise RuntimeError(f"package holds the competitor comparison: {unwanted[:3]}")
            bundle.extractall(directory, filter="data")
        extracted = directory / name
        if (extracted / CORPUS).read_bytes() != (ROOT / CORPUS).read_bytes():
            raise RuntimeError("the packaged test cases differ from the pinned file")
        # Prove this exact archive in a fresh target directory, as an installer
        # builds it: the default features, and no file outside the package.
        env["CARGO_TARGET_DIR"] = str(directory / "target")
        run("cargo", "build", "--locked", "--release", cwd=extracted, env=env)
        binary = directory / "target" / "release" / package["name"]
        report = directory / "report.md"
        # Run outside the package: the binary must not need a file beside it.
        run(str(binary), "--output", str(report), cwd=directory, env=env)
        if report.read_bytes() != (ROOT / "REPORT.md").read_bytes():
            raise RuntimeError("the packaged binary does not write the committed report")
        notice = subprocess.check_output([str(binary), "--notice"], cwd=directory, text=True)
        if notice != (ROOT / "corpus/LICENSE").read_text():
            raise RuntimeError("--notice does not print corpus/LICENSE")
        print(f"{name}.crate: {crate.stat().st_size} bytes, {len(names)} files")


if __name__ == "__main__":
    main()
