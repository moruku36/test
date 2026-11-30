// サンプル3: 値渡しとポインタ・スライス共有とcopy・rune文字数
// Goでのポインタの使い方、スライスの参照共有、UTF-8文字数（rune）を学びます。
package main

import (
	"fmt"
	"strings"
	"unicode/utf8"
)

// ポインタ (*string) を受け取ると、呼び出し元の文字列を直接変更できます
func appendExclamation(s *string) {
	*s += "!"
}

// 最初の半角スペースより前を取り出す
func firstWord(s string) string {
	if idx := strings.IndexByte(s, ' '); idx != -1 {
		return s[:idx]
	}
	return s
}

func main() {
	fmt.Println("=== Sample 03: ポインタ・スライス・rune ===")

	// 1. 値渡し（コピー）
	fmt.Println("\n[1] 値コピー (int)")
	a := 10
	b := a
	b += 5
	fmt.Printf("a = %d, b = %d（元の a は変わらない）\n", a, b)

	// 2. ポインタによる元の値の変更
	fmt.Println("\n[2] ポインタと UTF-8 文字数 (len vs RuneCountInString)")
	message := "Go楽しい"
	fmt.Printf("変更前: \"%s\"（バイト数: %d, 文字数: %d文字）\n",
		message, len(message), utf8.RuneCountInString(message))

	appendExclamation(&message)
	fmt.Printf("変更後: \"%s\"（バイト数: %d, 文字数: %d文字）\n",
		message, len(message), utf8.RuneCountInString(message))

	// 3. スライスの参照共有と copy()
	fmt.Println("\n[3] スライスの参照共有と copy()")
	orig := []int{1, 2, 3}
	shared := orig
	copied := make([]int, len(orig))
	copy(copied, orig)

	shared[0] = 99 // 元の配列を共有しているため orig[0] も変わる
	fmt.Printf("orig (shared経由で変更される): %v\n", orig)
	fmt.Printf("copied (独立したコピー): %v\n", copied)

	// 4. 文字列スライス
	fmt.Println("\n[4] 文字列スライス")
	sample1 := "Go 言語を学ぼう"
	sample2 := "単一の単語"
	fmt.Printf("\"%s\" の最初の単語 -> \"%s\"\n", sample1, firstWord(sample1))
	fmt.Printf("\"%s\" の最初の単語 -> \"%s\"\n", sample2, firstWord(sample2))
}
