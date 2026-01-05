package main

import (
	"bufio"
	"fmt"
	"net"
	"strings"
	"time"

	"github.com/chzyer/readline"
)

const SERVER_ADDR = "127.0.0.1:4000"

func main() {
	conn, err := net.Dial("tcp", SERVER_ADDR)
	if err != nil {
		fmt.Println(red("SERVER IS BUSY"))
		return
	}
	defer conn.Close()

	reader := bufio.NewReader(conn)
	writer := bufio.NewWriter(conn)

	// ---- Detect SERVER IS BUSY BEFORE ANY OUTPUT ----
	_ = conn.SetReadDeadline(time.Now().Add(50 * time.Millisecond))
	line, err := reader.ReadString('\n')
	_ = conn.SetReadDeadline(time.Time{}) // clear deadline

	if err == nil {
		line = strings.TrimSpace(line)
		if line == "SERVER IS BUSY" {
			fmt.Println(red("SERVER IS BUSY"))
			return
		}
	}
	// ------------------------------------------------

	// ONLY now we print UI
	rl, err := readline.New(prompt(true))
	if err != nil {
		return
	}
	defer rl.Close()

	fmt.Println("KVStore CLI")
	fmt.Println("Type HELP for available commands")

	for {
		input, err := rl.Readline()
		if err != nil {
			return
		}

		input = strings.TrimSpace(input)
		if input == "" {
			continue
		}

		upper := strings.ToUpper(input)

		if upper == "EXIT" {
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

		writer.WriteString(cmd + "\n")
		writer.Flush()

		readResponse(reader)
	}
}
