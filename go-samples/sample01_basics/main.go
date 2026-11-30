// サンプル1: 変数・:=・定数・基本型・複数戻り値関数
// Goの変数宣言（var / :=）、定数、配列とスライス、複数戻り値関数を学びます。
package main

import "fmt"

const AppLanguage = "Go"

// 2つの整数を足し算する関数
func add(a, b int) int {
	return a + b
}

// Goの関数は複数の値を同時に返せます（商と余り）
func divmod(a, b int) (int, int) {
	return a / b, a % b
}

func main() {
	fmt.Println("=== Sample 01: 変数・基本型・複数戻り値関数 ===")

	// 1. var と 短縮変数宣言 (:=) と 定数 (const)
	fmt.Println("\n[1] var・:=・const")
	var x int = 10
	count := 0 // 型推論される短縮変数宣言（関数内のみ使用可）
	fmt.Printf("x = %d, 変更前の count = %d\n", x, count)
	count++
	fmt.Printf("変更後の count = %d, 定数 AppLanguage = %s\n", count, AppLanguage)

	// 2. 基本的なデータ型・配列・スライス
	fmt.Println("\n[2] 基本的なデータ型")
	integer := -42
	decimal := 3.14
	isLearning := true
	language := "Go"
	fixed := [3]int{80, 90, 100} // 固定長配列
	slice := []int{10, 20, 30}   // 可変長スライス

	fmt.Printf("整数 (int): %d\n", integer)
	fmt.Printf("小数 (float64): %.2f\n", decimal)
	fmt.Printf("真偽値 (bool): %t\n", isLearning)
	fmt.Printf("文字列 (string): %s\n", language)
	fmt.Printf("配列 ([3]int): %v\n", fixed)
	fmt.Printf("スライス ([]int): %v\n", slice)

	// 3. 関数と複数戻り値
	fmt.Println("\n[3] 関数と複数戻り値")
	fmt.Printf("add(7, 8) = %d\n", add(7, 8))
	q, r := divmod(17, 5)
	fmt.Printf("divmod(17, 5) -> 商 = %d, 余り = %d\n", q, r)
}
