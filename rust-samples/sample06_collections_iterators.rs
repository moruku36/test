// サンプル6: コレクション（Vec, HashMap）・クロージャ・イテレータ
// データをまとめて扱い、メソッドチェーンでスマートに変換・集計する方法を学びます。

use std::collections::HashMap;

fn main() {
    println!("=== Sample 06: コレクション・クロージャ・イテレータ ===");

    // 1. Vec（可変長配列）とイテレータチェーン
    println!("\n[1] Vec とイテレータ（filter / map / sum）");
    let mut numbers = vec![10, 25, 40, 55, 70, 85];
    numbers.push(100);
    println!("元の数値リスト: {:?}", numbers);

    // クロージャは周りの変数（ここでは threshold）をキャプチャして使えます
    let threshold = 50;
    let doubled_large: Vec<i32> = numbers
        .iter()
        .filter(|&&n| n >= threshold)
        .map(|&n| n * 2)
        .collect();
    let total: i32 = doubled_large.iter().sum();

    println!("{} 以上の数を2倍した結果: {:?}", threshold, doubled_large);
    println!("その合計値: {}", total);

    // 2. HashMap を使った単語カウント
    println!("\n[2] HashMap による単語の出現回数カウント");
    let text = "rust is fast and rust is safe and fun";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        // entry().or_insert(0) はキーがなければ 0 を入れ、その値への可変参照を返します
        *counts.entry(word).or_insert(0) += 1;
    }

    // HashMap は順序が不定なので、Vec に移して「回数が多い順 -> 単語の辞書順」に並べ替えます
    let mut pairs: Vec<(&str, u32)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    println!("入力文: \"{}\"", text);
    println!("出現回数ランキング:");
    for (word, count) in &pairs {
        println!("  {}: {}回", word, count);
    }
}
