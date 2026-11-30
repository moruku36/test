// サンプル2: 初期化付きif・for（Goの唯一のループ）・switch
// Goではループ構文が for に統一されており、switch には暗黙の break があります。
package main

import (
	"fmt"
	"strconv"
	"strings"
)

func fizzbuzz(n int) string {
	switch {
	case n%15 == 0:
		return "FizzBuzz"
	case n%3 == 0:
		return "Fizz"
	case n%5 == 0:
		return "Buzz"
	default:
		return strconv.Itoa(n)
	}
}

func grade(score int) string {
	switch {
	case score >= 90:
		return "A（素晴らしい）"
	case score >= 80:
		return "B（良い）"
	case score >= 70:
		return "C（合格）"
	default:
		return "D（再挑戦）"
	}
}

func main() {
	fmt.Println("=== Sample 02: 条件分岐とループ ===")

	// 1. 初期化ステートメント付き if
	// score はこの if/else ブロック内でのみ有効です
	fmt.Println("\n[1] 初期化付き if")
	if score := 85; score >= 80 {
		fmt.Printf("点数 %d: 合格（優秀）\n", score)
	} else {
		fmt.Printf("点数 %d: もう少し\n", score)
	}

	// 2. 標準的な for ループ（1から5までの合計）
	fmt.Println("\n[2] 標準的な for ループ")
	total := 0
	for i := 1; i <= 5; i++ {
		total += i
	}
	fmt.Printf("1から5までの合計 = %d\n", total)

	// 3. while スタイルの for ループ
	fmt.Println("\n[3] while スタイルの for")
	countdown := 3
	for countdown > 0 {
		fmt.Printf("カウントダウン: %d\n", countdown)
		countdown--
	}
	fmt.Println("スタート！")

	// 4. 無限ループと break
	fmt.Println("\n[4] break によるループ終了")
	counter := 0
	doubled := 0
	for {
		counter++
		if counter == 5 {
			doubled = counter * 2
			break
		}
	}
	fmt.Printf("counter == 5 で break した値 (counter * 2) = %d\n", doubled)

	// 5. switch による FizzBuzz (1〜15)
	fmt.Println("\n[5] switch による FizzBuzz")
	var fbResults []string
	for n := 1; n <= 15; n++ {
		fbResults = append(fbResults, fizzbuzz(n))
	}
	fmt.Printf("1〜15: %s\n", strings.Join(fbResults, ", "))

	// 6. switch による成績判定
	fmt.Println("\n[6] switch による成績判定")
	for _, s := range []int{95, 82, 74, 60} {
		fmt.Printf("点数 %d -> 評価: %s\n", s, grade(s))
	}
}
