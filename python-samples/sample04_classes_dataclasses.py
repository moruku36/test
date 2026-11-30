# サンプル4: クラス・@dataclass・Protocol（構造的部分型）
# dataclass によるデータ定義と Protocol を使った共通インターフェースを学びます。

from dataclasses import dataclass
import math
from typing import Protocol


class Describe(Protocol):
    """describe() メソッドを持つ型を表すプロトコル（ダックタイピングを型チェック可能に）。"""

    def describe(self) -> str: ...


@dataclass
class Student:
    name: str
    scores: list[int]

    def average(self) -> float:
        if not self.scores:
            return 0.0
        return sum(self.scores) / len(self.scores)

    def describe(self) -> str:
        return (
            f"学生: {self.name}"
            f"（受験数: {len(self.scores)}回, 平均点: {self.average():.1f}点）"
        )


@dataclass
class Circle:
    radius: float

    def area(self) -> float:
        return math.pi * self.radius**2

    def describe(self) -> str:
        return f"図形: 円（半径 {self.radius:.1f}）-> 面積: {self.area():.2f}"


@dataclass
class Rectangle:
    width: float
    height: float

    def area(self) -> float:
        return self.width * self.height

    def describe(self) -> str:
        return (
            f"図形: 長方形（幅 {self.width:.1f}, 高さ {self.height:.1f}）"
            f"-> 面積: {self.area():.2f}"
        )


def print_description(item: Describe) -> None:
    print(item.describe())


def main() -> None:
    print("=== Sample 04: クラス・@dataclass・Protocol ===")
    print()

    student = Student(name="田中太郎", scores=[85, 92, 78, 96, 88])
    circle = Circle(radius=3.0)
    rect = Rectangle(width=4.0, height=5.0)

    print_description(student)
    print_description(circle)
    print_description(rect)


if __name__ == "__main__":
    main()
