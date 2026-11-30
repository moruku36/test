// サンプル4: 構造体・メソッド・暗黙的インターフェース
// Goの「implements を書かない暗黙的なインターフェース実装」を学びます。
package main

import (
	"fmt"
	"math"
)

// Describer インターフェース: Describe() string を実装していればどの型でも満たせます
type Describer interface {
	Describe() string
}

type Student struct {
	Name   string
	Scores []int
}

func (s Student) Average() float64 {
	if len(s.Scores) == 0 {
		return 0.0
	}
	sum := 0
	for _, score := range s.Scores {
		sum += score
	}
	return float64(sum) / float64(len(s.Scores))
}

func (s Student) Describe() string {
	return fmt.Sprintf("学生: %s（受験数: %d回, 平均点: %.1f点）",
		s.Name, len(s.Scores), s.Average())
}

type Circle struct {
	Radius float64
}

func (c Circle) Area() float64 {
	return math.Pi * c.Radius * c.Radius
}

func (c Circle) Describe() string {
	return fmt.Sprintf("図形: 円（半径 %.1f）-> 面積: %.2f", c.Radius, c.Area())
}

type Rectangle struct {
	Width  float64
	Height float64
}

func (r Rectangle) Area() float64 {
	return r.Width * r.Height
}

func (r Rectangle) Describe() string {
	return fmt.Sprintf("図形: 長方形（幅 %.1f, 高さ %.1f）-> 面積: %.2f",
		r.Width, r.Height, r.Area())
}

func printDescription(d Describer) {
	fmt.Println(d.Describe())
}

func main() {
	fmt.Println("=== Sample 04: 構造体・メソッド・インターフェース ===")
	fmt.Println()

	student := Student{
		Name:   "田中太郎",
		Scores: []int{85, 92, 78, 96, 88},
	}
	circle := Circle{Radius: 3.0}
	rect := Rectangle{Width: 4.0, Height: 5.0}

	printDescription(student)
	printDescription(circle)
	printDescription(rect)
}
