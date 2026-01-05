package main

import "fmt"

//HELP command

func showHelp() {
	fmt.Println(blue("PUT <key> : <value>") + "    store or overwrite a value")
	fmt.Println(blue("GET <key>") + "              retrieve a single value")
	fmt.Println(blue("DELETE <key>") + "           remove a key")
	fmt.Println(blue("SAVE") + "                   persist data to disk")
	fmt.Println(blue("HELP") + "                   show this help")
	fmt.Println(blue("EXIT") + "                   exit the CLI")
}
