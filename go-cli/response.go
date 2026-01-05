package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

func readResponse(reader *bufio.Reader) {
	var lines []string

	for {
		line, err := reader.ReadString('\n')
		if err != nil {
			fmt.Println(red("error: connection lost"))
			os.Exit(1)
		}

		line = strings.TrimSpace(line)

		// Blank line = end of response (ONLY rule)
		if line == "" {
			break
		}

		lines = append(lines, line)
	}

	// Print response
	if len(lines) == 0 {
		return
	}

	// Multi-line response (future-proof)
	if len(lines) > 1 {
		fmt.Printf("%d results:\n", len(lines))
		for _, l := range lines {
			fmt.Println(l)
		}
		return
	}

	// Single-line response
	fmt.Println(lines[0])
}
