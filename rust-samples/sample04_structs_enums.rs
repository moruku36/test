// サンプル4: 構造体・メソッド・列挙型（データ付き）・トレイト
// Rustでデータ型と振る舞いを定義する方法を学びます。

use std::f64::consts::PI;

// トレイト: 型が持つべき共通の振る舞い（他言語のインターフェースに近い）
trait Describe {
    fn describe(&self) -> String;
}

// 構造体: 複数の関連データをまとめる
struct Student {
    name: String,
    scores: Vec<u32>,
}

impl Student {
    // 関連関数（コンストラクタとしてよく使う `new`）
    fn new(name: &str, scores: Vec<u32>) -> Self {
        Self {
            name: String::from(name),
            scores,
        }
    }

    // メソッド（`&self` を受け取る）
    fn average(&self) -> f64 {
        if self.scores.is_empty() {
            return 0.0;
        }
        let sum: u32 = self.scores.iter().sum();
        sum as f64 / self.scores.len() as f64
    }
}

impl Describe for Student {
    fn describe(&self) -> String {
        format!(
            "学生: {}（受験数: {}回, 平均点: {:.1}点）",
            self.name,
            self.scores.len(),
            self.average()
        )
    }
}

// 列挙型（enum）: バリアントごとに異なるデータを持たせられます
enum Shape {
    Circle(f64),
    Rectangle { width: f64, height: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
        }
    }
}

impl Describe for Shape {
    fn describe(&self) -> String {
        match self {
            Shape::Circle(radius) => {
                format!("図形: 円（半径 {:.1}）-> 面積: {:.2}", radius, self.area())
            }
            Shape::Rectangle { width, height } => {
                format!(
                    "図形: 長方形（幅 {:.1}, 高さ {:.1}）-> 面積: {:.2}",
                    width,
                    height,
                    self.area()
                )
            }
        }
    }
}

// トレイト境界（`&impl Describe`）を使うと、Describeを実装したどんな型でも受け取れます
fn print_description(item: &impl Describe) {
    println!("{}", item.describe());
}

fn main() {
    println!("=== Sample 04: 構造体・列挙型・トレイト ===");

    let student = Student::new("田中太郎", vec![85, 92, 78, 96, 88]);
    let circle = Shape::Circle(3.0);
    let rect = Shape::Rectangle {
        width: 4.0,
        height: 5.0,
    };

    println!();
    print_description(&student);
    print_description(&circle);
    print_description(&rect);
}
