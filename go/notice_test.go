package constants_test

import (
	"os"
	"testing"
)

// The copy in go/ is the same file as the root NOTICE, so the package carries the licence texts.
func TestNoticeCopyMatchesRoot(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	copied, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	if string(root) != string(copied) {
		t.Fatal("go/NOTICE differs from NOTICE; run python3 -I tools/third_party_notices.py --write")
	}
}
