// サンプル5: (値, bool)・(値, error)・errors.Is・defer
// Goにおける「例外を使わない明示的なエラーハンドリング」を学びます。
package main

import (
	"errors"
	"fmt"
	"strconv"
)

var ErrDivideByZero = errors.New("0で割ることはできません")

// Goでは「見つかったか」を (値, bool) で返す慣習があります
func findIndex(numbers []int, target int) (int, bool) {
	for i, n := range numbers {
		if n == target {
			return i, true
		}
	}
	return 0, false
}

func divide(a, b float64) (float64, error) {
	if b == 0 {
		return 0, ErrDivideByZero
	}
	return a / b, nil
}

func parseAndDivide(aText, bText string) (float64, error) {
	a, err := strconv.ParseFloat(aText, 64)
	if err != nil {
		return 0, fmt.Errorf("'%s' は数値に変換できません: %w", aText, err)
	}
	b, err := strconv.ParseFloat(bText, 64)
	if err != nil {
		return 0, fmt.Errorf("'%s' は数値に変換できません: %w", bText, err)
	}
	return divide(a, b)
}

func deferDemo() {
	fmt.Println("deferDemo 開始")
	defer fmt.Println("  defer: 関数の終了直前に必ず実行されます")
	fmt.Println("deferDemo 処理中")
}

func main() {
	fmt.Println("=== Sample 05: エラーハンドリング (error / errors.Is / defer) ===")

	// 1. (値, bool) パターン
	fmt.Println("\n[1] (値, bool) パターン")
	nums := []int{10, 20, 30, 40}
	if idx, ok := findIndex(nums, 30); ok {
		fmt.Printf("30 はインデックス %d にあります\n", idx)
	} else {
		fmt.Println("30 は見つかりませんでした")
	}

	if idx, ok := findIndex(nums, 99); ok {
		fmt.Printf("99 はインデックス %d にあります\n", idx)
	} else {
		fmt.Println("99 は見つかりませんでした")
	}

	// 2. (値, error) と errors.Is
	fmt.Println("\n[2] (値, error) と errors.Is")
	cases := [][2]string{{"10", "4"}, {"10", "0"}, {"abc", "2"}}
	for _, pair := range cases {
		value, err := parseAndDivide(pair[0], pair[1])
		if err != nil {
			if errors.Is(err, ErrDivideByZero) {
				fmt.Printf("%s ÷ %s -> エラー: %v（ErrDivideByZero を errors.Is で検知）\n",
					pair[0], pair[1], err)
			} else {
				fmt.Printf("%s ÷ %s -> エラー: %v\n", pair[0], pair[1], err)
			}
			continue
		}
		fmt.Printf("%s ÷ %s = %g\n", pair[0], pair[1], value)
	}

	// 3. defer による遅延実行
	fmt.Println("\n[3] defer による後処理")
	deferDemo()
}
