package main

//Terminal UI
//ANSI color codes

const (
	Reset  = "\033[0m"
	Yellow = "\033[33m"
	Blue   = "\033[34m"
	Red    = "\033[31m"
)

func prompt(connected bool) string {
	if connected {
		return Yellow + "kvstore (connected) > " + Reset
	}
	return Yellow + "kvstore (disconnected) > " + Reset
}

func blue(text string) string {
	return Blue + text + Reset
}

func red(text string) string {
	return Red + text + Reset
}
