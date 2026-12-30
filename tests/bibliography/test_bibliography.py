"""Tests of tools/bibliography.py on a small sample tree (each runs in well under a second)."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"

SRC = (
    "/// Alpha.\n/// # See also\n/// * x\npub fn alpha() {}\n\n"
    "/// Beta.\npub fn beta() {}\n"
)
WORKS = (
    '[smith2000]\nkind = "paper"\nauthors = ["Smith"]\ntitle = "A paper"\nyear = 2000\n'
    'checked = "no"\n'
)
FUNCS = (
    '["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [{ work = "smith2000", locator = "eq 1", read = "direct", role = "formula" }]\n\n'
    '["beta"]\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n'
)
METHODS = "# Methods\n\n## alpha\n\ntext\n\n## beta\n\ntext\n"


def run(root: Path, flag: str) -> subprocess.CompletedProcess:
    """Run the tool on a sample root, spawned without a shell."""
    # The command is this interpreter and the tool of this repository: no outside input.
    argv = [sys.executable, "-I", str(TOOL), flag, "--root", str(root)]
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        acts = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1), (os.POSIX_SPAWN_DUP2, err.fileno(), 2)]
        pid = os.posix_spawn(sys.executable, argv, os.environ, file_actions=acts)
        _, status = os.waitpid(pid, 0)
        out.seek(0)
        err.seek(0)
        return subprocess.CompletedProcess(
            argv, os.waitstatus_to_exitcode(status), out.read().decode(), err.read().decode())


class Sample(unittest.TestCase):
    """A sample tree that is green, changed by each test."""

    def setUp(self) -> None:
        """Make the sample tree and write the generated files."""
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.put("src/lib.rs", SRC)
        self.put("docs/bibliography/works.toml", WORKS)
        self.put("docs/bibliography/functions.toml", FUNCS)
        self.put("docs/methods/m.md", METHODS)
        self.put("docs/missing-citations.txt", "")
        self.put("docs/bibliography/first-gaps.txt", "")
        assert run(self.root, "--write").returncode == 0

    def tearDown(self) -> None:
        """Remove the sample tree."""
        self._tmp.cleanup()

    def put(self, rel: str, text: str) -> None:
        """Write a file of the sample tree."""
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def fails(self, *words: str) -> None:
        """Assert that the check fails and names every word."""
        r = run(self.root, "--check")
        assert r.returncode == 1, r.stdout
        for w in words:
            assert w in r.stdout

    def regenerate(self) -> None:
        """Write the generated files again after a change of the sample."""
        assert run(self.root, "--write").returncode == 0

    def test_green(self) -> None:
        """The sample passes, and --write twice gives the same files."""
        assert run(self.root, "--check").returncode == 0
        before = (self.root / "src/lib.rs").read_text()
        self.regenerate()
        assert (self.root / "src/lib.rs").read_text() == before
        assert before.count("# References") == 2

    def test_new_function_without_entry(self) -> None:
        """A new public function with no entry fails and is named."""
        self.put("src/lib.rs", SRC + "pub fn gamma() {}\n")
        self.fails("gamma")

    def test_impl_method_without_entry(self) -> None:
        """A public method of a type is named Type::method."""
        self.put("src/lib.rs", SRC + "pub struct T;\nimpl T {\n    pub fn go(&self) {}\n}\n")
        self.fails("T::go")

    def test_gap_name_not_in_first_gaps(self) -> None:
        """A gap line for a name that is not in first-gaps.txt fails."""
        self.put("src/lib.rs", SRC + "pub fn gamma() {}\n")
        self.put("docs/missing-citations.txt", "gamma\tnext part\n")
        self.fails("gamma", "first-gaps.txt")

    def test_gap_name_in_first_gaps_is_green(self) -> None:
        """A gap line for a listed name with a reason passes."""
        self.put("src/lib.rs", SRC + "pub fn gamma() {}\n")
        self.put("docs/missing-citations.txt", "gamma\tnext part\n")
        self.put("docs/bibliography/first-gaps.txt", "gamma\n")
        self.regenerate()
        assert run(self.root, "--check").returncode == 0

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        """A ref with read none and no derivation is incomplete and must be a gap."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace(
            'locator = "eq 1", read = "direct"', 'locator = "missing", read = "none"'))
        self.regenerate()
        self.fails("alpha", "missing-citations.txt")

    def test_complete_function_in_gap_list(self) -> None:
        """A complete function in the gap list fails."""
        self.put("docs/missing-citations.txt", "alpha\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "alpha\n")
        self.fails("alpha", "complete")

    def test_name_not_in_src(self) -> None:
        """An entry or a gap line for a name that is not in src/ fails."""
        self.put("docs/bibliography/functions.toml", FUNCS + '\n["ghost"]\nkind = "definition"\n')
        self.fails("ghost", "no such public function")

    def test_ref_names_no_work(self) -> None:
        """A ref to a work that is not in works.toml fails."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace("smith2000", "nobody1999"))
        self.fails("nobody1999")

    def test_via_missing(self) -> None:
        """A via ref without a via key fails."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace('"direct"', '"via"'))
        self.fails("via")

    def test_heading_missing(self) -> None:
        """A method heading that is not in the file fails."""
        self.put("docs/methods/m.md", "# Methods\n\n## beta\n\ntext\n")
        self.fails("heading missing", "alpha")

    def test_direct_ref_without_locator(self) -> None:
        """A direct ref with no locator fails."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace('locator = "eq 1", ', ""))
        self.fails("locator")

    def test_written_file_differs(self) -> None:
        """A file in git that differs from what --write gives fails; the made files are written."""
        self.put("docs/bibliography/works.bib", "changed\n")
        assert run(self.root, "--check").returncode == 0
        assert (self.root / "docs/bibliography/works.bib").read_text() != "changed\n"
        self.put("docs/pages/bibliography.md", "changed\n")
        assert run(self.root, "--check").returncode == 0
        assert (self.root / "docs/pages/bibliography.md").read_text() != "changed\n"
        text = (self.root / "src/lib.rs").read_text()
        self.put("src/lib.rs", text.replace("# References", "# Refs"))
        self.fails("lib.rs")

    def test_spec_citation_may_not_say_more(self) -> None:
        """A spec citation with work: and read direct fails when the register says none."""
        self.put("docs/bibliography/functions.toml", FUNCS.replace(
            'locator = "eq 1", read = "direct"', 'locator = "missing", read = "none"'))
        self.put("docs/missing-citations.txt", "alpha\tx\n")
        self.put("docs/bibliography/first-gaps.txt", "alpha\n")
        self.regenerate()
        self.put("spec/s.yaml", "citations:\n- source: x\n  work: smith2000\n  read: direct\n")
        self.fails("s.yaml", "more than the register")
        self.put("spec/s.yaml", "citations:\n- source: x\n  work: smith2000\n  read: none\n")
        assert run(self.root, "--check").returncode == 0


if __name__ == "__main__":
    unittest.main()
