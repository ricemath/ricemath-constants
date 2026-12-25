// Package fixture reads the tab-separated reference files that tools/oracle writes into tests/data/.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

// Rows gives the rows of a file as maps from the column name to the text.
func Rows(path string) ([]map[string]string, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	var head []string
	line := 0
	var out []map[string]string
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		line++
		cols := strings.Split(sc.Text(), "\t")
		if head == nil {
			head = cols
			continue
		}
		if len(cols) != len(head) {
			return nil, fmt.Errorf("fixture %s line %d: %d columns, want %d", path, line, len(cols), len(head))
		}
		row := map[string]string{}
		for i, h := range head {
			if i < len(cols) {
				row[h] = cols[i]
			}
		}
		out = append(out, row)
	}
	if err := sc.Err(); err != nil {
		return nil, fmt.Errorf("fixture %s: %w", path, err)
	}
	if head == nil {
		return nil, fmt.Errorf("fixture %s: no header line", path)
	}
	return out, nil
}
