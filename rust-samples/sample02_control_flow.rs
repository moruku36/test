// サンプル2: 条件分岐とループ（if式, for, while, loop, match）
// Rustの制御構文は「値を返す式」や「網羅性チェック」が特徴です。

// match とタプルを使った FizzBuzz
fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => String::from("FizzBuzz"),
        (0, _) => String::from("Fizz"),
        (_, 0) => String::from("Buzz"),
        _ => n.to_string(),
    }
}

// 範囲パターン（..=）を使った成績判定
fn grade(score: u32) -> &'static str {
    match score {
        90..=100 => "A（素晴らしい）",
        80..=89 => "B（良い）",
        70..=79 => "C（合格）",
        _ => "D（再挑戦）",
    }
}

fn main() {
    println!("=== Sample 02: 条件分岐とループ ===");

    // 1. if 式（条件分岐から直接値を返す）
    println!("\n[1] if 式");
    let score = 85;
    let result = if score >= 80 {
        "合格（優秀）"
    } else {
        "もう少し"
    };
    println!("点数 {}: {}", score, result);

    // 2. for ループと範囲（1..=5 は 5 を含む）
    println!("\n[2] for ループ");
    let mut total = 0;
    for n in 1..=5 {
        total += n;
    }
    println!("1から5までの合計 = {}", total);

    // 3. while ループ
    println!("\n[3] while ループ");
    let mut countdown = 3;
    while countdown > 0 {
        println!("カウントダウン: {}", countdown);
        countdown -= 1;
    }
    println!("スタート！");

    // 4. loop（無限ループと break による値の返却）
    println!("\n[4] loop で値を返す");
    let mut counter = 0;
    let doubled = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2;
        }
    };
    println!("loopが返した値 (counter == 5 のとき counter * 2) = {}", doubled);

    // 5. match による FizzBuzz (1〜15)
    println!("\n[5] match による FizzBuzz");
    let mut fb_results = Vec::new();
    for n in 1..=15 {
        fb_results.push(fizzbuzz(n));
    }
    println!("1〜15: {}", fb_results.join(", "));

    // 6. match の範囲パターン
    println!("\n[6] match の範囲パターンで成績判定");
    for s in [95, 82, 74, 60] {
        println!("点数 {} -> 評価: {}", s, grade(s));
    }
}
