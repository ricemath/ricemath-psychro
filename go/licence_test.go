package psychro

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

func TestLicenceFilesExist(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

func TestLicenceCopiesEqualRootFiles(t *testing.T) {
	for _, name := range licenceFiles {
		original := repoFile(t, name)
		copied, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(original, copied) {
			t.Errorf("go/%s differs from the root file %s", name, name)
		}
	}
}
