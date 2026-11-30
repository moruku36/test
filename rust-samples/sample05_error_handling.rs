// サンプル5: エラーハンドリング（Option, Result, if let, unwrap_or, ?演算子）
// Rustには null や例外がなく、型（Option と Result）で安全に表現します。

// 値の「ある / ない」を Option<usize> で返す関数
fn find_index(numbers: &[i32], target: i32) -> Option<usize> {
    for (index, &num) in numbers.iter().enumerate() {
        if num == target {
            return Some(index);
        }
    }
    None
}

// 成功(Ok) または 失敗(Err) を Result<f64, String> で返す関数
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("0で割ることはできません"));
    }
    Ok(a / b)
}

// `?` 演算子を使って、エラーが起きたら呼び出し元へそのまま返す関数
fn parse_and_divide(a_text: &str, b_text: &str) -> Result<f64, String> {
    let a: f64 = a_text
        .parse()
        .map_err(|_| format!("'{}' は数値に変換できません", a_text))?;
    let b: f64 = b_text
        .parse()
        .map_err(|_| format!("'{}' は数値に変換できません", b_text))?;
    divide(a, b)
}

fn main() {
    println!("=== Sample 05: エラーハンドリング (Option / Result) ===");

    // 1. Option<T> の扱い方
    println!("\n[1] Option<T>（値があるかもしれない）");
    let nums = [10, 20, 30, 40];

    // match で全パターンを処理する
    match find_index(&nums, 30) {
        Some(idx) => println!("30 はインデックス {} にあります", idx),
        None => println!("30 は見つかりませんでした"),
    }

    // if let で「値があるとき」を中心に取り出す
    if let Some(idx) = find_index(&nums, 99) {
        println!("99 はインデックス {} にあります", idx);
    } else {
        println!("99 は見つかりませんでした");
    }

    // unwrap_or で値がないときのデフォルト値を指定する
    let out_of_bounds = nums.get(10).copied().unwrap_or(0);
    println!("範囲外 nums.get(10) のデフォルト値 = {}", out_of_bounds);

    // 2. Result<T, E> と `?` 演算子
    println!("\n[2] Result<T, E> と ? 演算子");
    for (a_text, b_text) in [("10", "4"), ("10", "0"), ("abc", "2")] {
        match parse_and_divide(a_text, b_text) {
            Ok(value) => println!("{} ÷ {} = {}", a_text, b_text, value),
            Err(err) => println!("{} ÷ {} -> エラー: {}", a_text, b_text, err),
        }
    }
}
