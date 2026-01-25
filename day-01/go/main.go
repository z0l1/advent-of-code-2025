package main

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
)

const (
	DIAL_MIN   = 0
	DIAL_MAX   = 99
	DIAL_CNT   = DIAL_MAX - DIAL_MIN + 1
	DIAL_START = 50
)

func main() {
	println(euclidean_division(1, DIAL_CNT))
	println(euclidean_division(-56, DIAL_CNT))
	println(euclidean_division(-1256, DIAL_CNT))

	return
	file, err := os.Open("../input.txt")
	if err != nil {
		fmt.Println("error opening input file: ", err)
		return
	}
	defer file.Close()

	scn := bufio.NewScanner(file)

	i := 0
	dial := DIAL_START
	zeroCnt := 0
	for scn.Scan() {
		i++
		line := scn.Text()
		rot, err := parseLine(line)
		if err != nil {
			fmt.Println("[ERR] parse i", i, "; line", line)
			continue
		}

		newDial := rotate(dial, rot)
		fmt.Println(dial, line, "=>", newDial)
		dial = newDial

		if dial == 0 {
			zeroCnt++
		}
	}

	fmt.Println("final dial: ", dial)
	fmt.Println("count of zero dials: ", zeroCnt)
	fmt.Println("lines read: ", i)
}

func parseLine(line string) (int, error) {
	if len(line) < 2 {
		return 0, errors.New("invalid line length: n < 2")
	}

	mul := 1
	if line[0] == 'L' {
		mul = -1
	}

	strNum := line[1:]
	num, err := strconv.Atoi(strNum)
	if err != nil {
		return 0, fmt.Errorf("could not parse '%s': %w", strNum, err)
	}

	return num * mul, nil
}

func rotate(dial, rotateBy int) int {
	rotateBy = rotateBy % DIAL_MAX
	res := dial + rotateBy

	if res > DIAL_MAX {
		return DIAL_MIN + (res - DIAL_MAX - 1)
	}

	if res < DIAL_MIN {
		dist := int(math.Abs((float64(DIAL_MIN - res))))
		return DIAL_MAX + 1 - dist
	}

	return res
}

// euclidean_division
//
// divident = (quotient * divisor) + remainder
func euclidean_division(divident, divisor int) (quotient, remainder int) {
	quotient = divident / divisor
	remainder = divident % divisor
	if remainder < 0 {
		remainder = remainder * -1
	}
	return
}

func euclidean_remainder(divident, divisor int) int {
	q, r := euclidean_division(divident, divisor)
	return q + r
}
