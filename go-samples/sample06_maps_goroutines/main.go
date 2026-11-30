// サンプル6: map・クロージャ・GoroutineとChannel
// Goのマップ集計、クロージャ、そして並行処理の基本（Goroutine & Channel）を学びます。
package main

import (
	"fmt"
	"sort"
	"strings"
)

func main() {
	fmt.Println("=== Sample 06: map・クロージャ・GoroutineとChannel ===")

	// 1. スライスとクロージャ
	fmt.Println("\n[1] スライスとクロージャ")
	numbers := []int{10, 25, 40, 55, 70, 85}
	numbers = append(numbers, 100)
	fmt.Printf("元の数値リスト: %v\n", numbers)

	threshold := 50
	transform := func(n int) (int, bool) {
		return n * 2, n >= threshold
	}

	var doubledLarge []int
	total := 0
	for _, n := range numbers {
		if val, ok := transform(n); ok {
			doubledLarge = append(doubledLarge, val)
			total += val
		}
	}
	fmt.Printf("%d 以上の数を2倍した結果: %v\n", threshold, doubledLarge)
	fmt.Printf("その合計値: %d\n", total)

	// 2. map を使った単語カウント
	fmt.Println("\n[2] map による単語の出現回数カウント")
	text := "go is fast and go is simple and fun"
	counts := make(map[string]int)
	for _, word := range strings.Fields(text) {
		counts[word]++
	}

	type wordCount struct {
		word  string
		count int
	}
	var pairs []wordCount
	for w, c := range counts {
		pairs = append(pairs, wordCount{word: w, count: c})
	}
	sort.Slice(pairs, func(i, j int) bool {
		if pairs[i].count != pairs[j].count {
			return pairs[i].count > pairs[j].count
		}
		return pairs[i].word < pairs[j].word
	})

	fmt.Printf("入力文: \"%s\"\n", text)
	fmt.Println("出現回数ランキング:")
	for _, p := range pairs {
		fmt.Printf("  %s: %d回\n", p.word, p.count)
	}

	// 3. Goroutine と Channel による並行処理
	fmt.Println("\n[3] Goroutine と Channel")
	ch := make(chan int)
	go func() {
		defer close(ch)
		for i := 1; i <= 4; i++ {
			ch <- i * i
		}
	}()

	var squares []int
	for v := range ch {
		squares = append(squares, v)
	}
	fmt.Printf("Goroutineから受信した2乗値: %v\n", squares)
}
