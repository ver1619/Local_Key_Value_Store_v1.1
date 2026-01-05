package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
)

//Response handler for CLI

func readResponse(reader *bufio.Reader) {
	var lines []string

	for {
		line, err := reader.ReadString('\n')
		if err != nil {
			fmt.Println(red("error: connection lost"))
			os.Exit(1)
		}

		line = strings.TrimSpace(line)

		// Blank line = end of response
		if line == "" {
			break
		}

		lines = append(lines, line)
	}

	// No response
	if len(lines) == 0 {
		return
	}

	// Multi-line response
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
