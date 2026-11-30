// サンプル1: 変数・不変性・シャドーイング・基本型・関数と式
// Rustの基本的な変数宣言と「式（値を返す）」の考え方を学びます。

// 2つの整数を足し算する関数
// 最後の行にセミコロン(;)を書かないことで、その式の結果が戻り値になります。
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("=== Sample 01: 変数・型・関数と式 ===");

    // 1. 不変（イミュータブル）と可変（ミュータブル）
    // Rustの変数はデフォルトで「不変（値を変更できない）」です。
    let x = 10;
    // x = 20; // コメントを外すとコンパイルエラーになります（再代入不可）
    println!("\n[1] 不変と可変");
    println!("不変な変数 x = {}", x);

    // 値を後から変更したい場合は `mut` を付けます。
    let mut count = 0;
    println!("変更前の count = {}", count);
    count += 1;
    println!("変更後の count = {}", count);

    // 2. シャドーイング（Shadowing）
    // 同じ変数名で `let` し直すと、前の変数を隠して新しい値や別の型に作り直せます。
    println!("\n[2] シャドーイング");
    let value = 5;
    println!("最初の value (i32) = {}", value);
    let value = value * 2;
    println!("2倍した value (i32) = {}", value);
    let value = format!("値は {}", value);
    println!("文字列に変換した value (String) = {}", value);

    // 3. 基本的なデータ型（スカラー型・複合型）
    println!("\n[3] 基本的なデータ型");
    let integer: i32 = -42; // 符号付き32ビット整数
    let decimal: f64 = 3.14; // 64ビット浮動小数点数
    let is_learning: bool = true; // 真偽値
    let language: &str = "Rust"; // 文字列スライス
    let user: (&str, u32) = ("田中", 25); // タプル（異なる型をまとめられる）
    let scores: [i32; 3] = [80, 90, 100]; // 配列（固定長で同じ型のみ）

    println!("整数 (i32): {}", integer);
    println!("小数 (f64): {}", decimal);
    println!("真偽値 (bool): {}", is_learning);
    println!("文字列スライス (&str): {}", language);
    println!("タプル ((&str, u32)): 名前={}, 年齢={}", user.0, user.1);
    println!("配列 ([i32; 3]): {:?}", scores);

    // 4. 関数とブロック式
    println!("\n[4] 関数とブロック式");
    let sum = add(7, 8);
    println!("add(7, 8) = {}", sum);

    // `{ ... }` のブロック自体も式であり、最後の式（セミコロンなし）の値を返します。
    let area = {
        let width = 4;
        let height = 5;
        width * height
    };
    println!("ブロック式で計算した面積 (4 * 5) = {}", area);
}
