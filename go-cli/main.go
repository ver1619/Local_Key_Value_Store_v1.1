package main

import (
	"bufio"
	"fmt"
	"net"
	"strings"

	"github.com/chzyer/readline"
)

const SERVER_ADDR = "127.0.0.1:4000"

func main() {
	conn, err := net.Dial("tcp", SERVER_ADDR)
	connected := err == nil

	var reader *bufio.Reader
	var writer *bufio.Writer

	if connected {
		defer conn.Close()
		reader = bufio.NewReader(conn)
		writer = bufio.NewWriter(conn)
	}

	rl, err := readline.New(prompt(connected))
	if err != nil {
		fmt.Println("error: failed to start CLI")
		return
	}
	defer rl.Close()

	fmt.Println("KVStore CLI")
	fmt.Println("Type HELP for available commands")

	for {
		line, err := rl.Readline()
		if err != nil {
			fmt.Println("bye")
			return
		}

		input := strings.TrimSpace(line)
		if input == "" {
			continue
		}

		upper := strings.ToUpper(input)

		// CLI commands
		if upper == "EXIT" {
			fmt.Println("bye")
			return
		}

		if upper == "HELP" {
			showHelp()
			continue
		}

		cmd, err := parseCommand(input)
		if err != nil {
			fmt.Println(red("error: " + err.Error()))
			continue
		}

		parts := strings.Fields(input)
		fmt.Println(blue(parts[0]) + input[len(parts[0]):])

		if !connected {
			fmt.Println(red("error: not connected to server"))
			continue
		}

		writer.WriteString(cmd + "\n")
		writer.Flush()

		readResponse(reader)
	}
}
