// サンプル3: 所有権・ムーブ・借用（参照）・スライス
// Rust最大の強みである「所有権システム」の基本を学びます。

// 不変借用（&str）を受け取るので、呼び出し元の所有権は奪いません。
// 注意: `.len()` はバイト数、`.chars().count()` は文字数を返します（日本語は1文字3バイト）。
fn char_count(s: &str) -> usize {
    s.chars().count()
}

// 可変借用（&mut String）を受け取ることで、元の文字列を直接書き換えられます。
fn append_exclamation(s: &mut String) {
    s.push_str("!");
}

// 文字列スライス（&str）を返す関数
// 半角スペース ' ' はASCII（1バイト）なので、見つかったバイト位置でスライスしてもUTF-8境界が壊れません。
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(index) => &s[..index],
        None => s,
    }
}

fn main() {
    println!("=== Sample 03: 所有権・借用・スライス ===");

    // 1. Copy 型（スタックに収まる小さな値）
    // 整数などは代入しても値がコピーされるため、元の変数もそのまま使えます。
    println!("\n[1] Copy 型のコピー");
    let a = 10;
    let b = a;
    println!("a = {}, b = {}（両方使える）", a, b);

    // 2. 所有権のムーブ（Move）
    // String などヒープ領域にデータを持つ型は、代入すると所有権が移動（ムーブ）します。
    println!("\n[2] 所有権のムーブ");
    let s1 = String::from("hello");
    let s2 = s1;
    // 下の行のコメントを外すと「value borrowed here after move」というコンパイルエラーになります。
    // println!("s1 = {}", s1);
    println!("ムーブ先の s2 = {}（s1 はもう使えない）", s2);

    // 3. 明示的なコピー（clone）
    // データを丸ごと複製したい場合は `.clone()` を明示的に呼び出します。
    println!("\n[3] clone() による明示的な複製");
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}（cloneしたので両方使える）", s2, s3);

    // 4. 不変借用と可変借用
    println!("\n[4] 不変借用 (&) と可変借用 (&mut)");
    let mut message = String::from("Rust楽しい");
    println!(
        "変更前: \"{}\"（文字数: {}文字）",
        message,
        char_count(&message)
    );

    append_exclamation(&mut message);
    println!(
        "変更後: \"{}\"（文字数: {}文字）",
        message,
        char_count(&message)
    );

    // 5. 文字列スライス (&str)
    println!("\n[5] 文字列スライス");
    let sample1 = "Rust 言語を学ぼう";
    let sample2 = "単一の単語";
    println!("\"{}\" の最初の単語 -> \"{}\"", sample1, first_word(sample1));
    println!("\"{}\" の最初の単語 -> \"{}\"", sample2, first_word(sample2));
}
