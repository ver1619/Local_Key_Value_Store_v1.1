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

	// ---- SERVER RESPONSE ----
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

	// CLI UI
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
			fmt.Println(blue("PUT <key> : <value>") + "    store or overwrite a value")
			fmt.Println(blue("GET <key>") + "              retrieve a single value")
			fmt.Println(blue("DELETE <key>") + "           remove a key")
			fmt.Println(blue("SAVE") + "                   persist data to disk")
			fmt.Println(blue("HELP") + "                   show this help")
			fmt.Println(blue("EXIT") + "                   exit the CLI")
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
