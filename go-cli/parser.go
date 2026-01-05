package main

import (
	"fmt"
	"strings"
)

// Command parsing layer for the CLI
//Does NOT execute commands
//Responsible for only syntax validation

func parseCommand(input string) (string, error) {
	input = strings.TrimSpace(input)
	upper := strings.ToUpper(input)

	switch {
	case strings.HasPrefix(upper, "PUT "):
		return parsePut(input)

	case strings.HasPrefix(upper, "GET "):
		parts := strings.Fields(input)
		if len(parts) != 2 {
			return "", fmt.Errorf("GET <key>")
		}
		return input, nil

	case strings.HasPrefix(upper, "DELETE "):
		parts := strings.Fields(input)
		if len(parts) != 2 {
			return "", fmt.Errorf("DELETE <key>")
		}
		return input, nil

	case upper == "SAVE":
		return "SAVE", nil

	case upper == "HELP":
		return "HELP", nil

	case upper == "EXIT":
		return "EXIT", nil

	default:
		return "", fmt.Errorf("unknown command")
	}
}

func parsePut(input string) (string, error) {
	if !strings.Contains(input, " : ") {
		return "", fmt.Errorf("PUT <key> : <value>")
	}

	parts := strings.SplitN(input, " : ", 2)
	if len(parts) != 2 {
		return "", fmt.Errorf("PUT <key> : <value>")
	}

	left := strings.TrimSpace(parts[0])
	value := strings.TrimSpace(parts[1])

	if value == "" {
		return "", fmt.Errorf("PUT <key> : <value>")
	}

	leftParts := strings.Fields(left)
	if len(leftParts) != 2 || strings.ToUpper(leftParts[0]) != "PUT" {
		return "", fmt.Errorf("PUT <key> : <value>")
	}

	return input, nil
}
