package main

import (
	"bufio"
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func main() {
	part1()
	part2()
}
func isFresh(id int, ranges []Interval) bool {
	for _, r := range ranges {
		if id >= r.LB && id <= r.UB {
			return true
		}
	}
	return false
}

func part1() {
	freshRanges, ids, err := parseFile("input.txt")
	if err != nil {
		panic(err)
	}

	freshCount := 0
	for _, id := range ids {
		if isFresh(id, freshRanges) {
			freshCount++
		}
	}

	fmt.Println("Number of fresh IDs part 1:", freshCount)
}

type Interval struct {
	LB int
	UB int
}

func parseFile(filename string) ([]Interval, []int, error) {
	file, err := os.Open(filename)
	if err != nil {
		return nil, nil, err
	}
	defer file.Close()

	scanner := bufio.NewScanner(file)

	var ranges []Interval
	var ids []int

	readingRanges := true
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if line == "" {
			readingRanges = false
			continue
		}

		if readingRanges {
			parts := strings.Split(line, "-")
			if len(parts) != 2 {
				return nil, nil, fmt.Errorf("invalid range: %s", line)
			}
			lb, _ := strconv.Atoi(parts[0])
			ub, _ := strconv.Atoi(parts[1])
			ranges = append(ranges, Interval{LB: lb, UB: ub})
		} else {
			id, _ := strconv.Atoi(line)
			ids = append(ids, id)
		}
	}

	if err := scanner.Err(); err != nil {
		return nil, nil, err
	}

	return ranges, ids, nil
}

func adjustRanges(ranges []Interval, removed Interval) []Interval {
	removedUB := removed.UB
	result := make([]Interval, 0, len(ranges))

	for _, r := range ranges {
		if r.UB > removedUB {
			newLB := r.LB
			if newLB < removedUB+1 {
				newLB = removedUB + 1
			}
			result = append(result, Interval{LB: newLB, UB: r.UB})
		}
	}
	return result
}

func lengthRec(ranges []Interval) int {
	if len(ranges) == 0 {
		return 0
	}

	first := ranges[0]
	rest := make([]Interval, len(ranges)-1)
	copy(rest, ranges[1:])

	length := first.UB - first.LB + 1

	return length + lengthRec(adjustRanges(rest, first))
}

func part2() {
	ranges, _, err := parseFile("input.txt")
	if err != nil {
		panic(err)
	}

	sort.Slice(ranges, func(i, j int) bool {
		return ranges[i].LB < ranges[j].LB
	})

	total := lengthRec(ranges)
	fmt.Println("Number of fresh IDs part 2:", total)
}
