# Rust 学習用サンプルコード集

Rust の基本文法から所有権・エラーハンドリング・コレクションまでを順番に学べる、6つの小さなサンプルプログラム集です（Rust Edition 2021 対応、外部クレート依存なし）。

## ファイル一覧

| No. | ファイル | 学ぶテーマ |
| --- | --- | --- |
| 1 | [sample01_basics.rs](sample01_basics.rs) | 変数・不変性・シャドーイング・基本型・関数と式 |
| 2 | [sample02_control_flow.rs](sample02_control_flow.rs) | 条件分岐とループ（`if` 式、`for`、`while`、`loop`、`match`） |
| 3 | [sample03_ownership.rs](sample03_ownership.rs) | 所有権・ムーブ・`clone`・借用（`&` / `&mut`）・スライス |
| 4 | [sample04_structs_enums.rs](sample04_structs_enums.rs) | 構造体・メソッド・列挙型（データ付き）・トレイト |
| 5 | [sample05_error_handling.rs](sample05_error_handling.rs) | `Option` と `Result`、`if let`、`unwrap_or`、`?` 演算子 |
| 6 | [sample06_collections_iterators.rs](sample06_collections_iterators.rs) | `Vec`・`HashMap`・クロージャ・イテレータチェーン |

[Cargo.toml](Cargo.toml) に 6 つのバイナリターゲットを登録しているため、`cargo` でも単体の `rustc` でも実行できます。

---

## 実行方法

### 方法 1: Cargo で実行する（推奨）

`rust-samples` ディレクトリに移動して、`--bin` で実行したいサンプル名を指定します。

```bash
cd rust-samples
cargo run --bin sample01_basics
cargo run --bin sample02_control_flow
cargo run --bin sample03_ownership
cargo run --bin sample04_structs_enums
cargo run --bin sample05_error_handling
cargo run --bin sample06_collections_iterators
```

全ファイルをまとめてコンパイル確認したい場合は次を実行します。

```bash
cargo check --bins
```

### 方法 2: `rustc` で単体コンパイルして実行する

Windows (PowerShell):

```powershell
cd rust-samples
rustc --edition 2021 sample01_basics.rs
.\sample01_basics.exe
```

macOS / Linux:

```bash
cd rust-samples
rustc --edition 2021 sample01_basics.rs
./sample01_basics
```

### 方法 3: ローカルに Rust がない場合（Rust Playground）

手元に `rustc` / `cargo` をインストールしていない場合は、ブラウザ上で動く公式の [Rust Playground](https://play.rust-lang.org/) に各 `.rs` ファイルの中身をそのまま貼り付けて **Run** を押すだけで実行できます（外部ライブラリを使っていないためそのまま動きます）。

---

## 各サンプルの解説

### 1. [sample01_basics.rs](sample01_basics.rs) — 変数・型・関数と式

#### 学べるポイント
- **デフォルトで不変（Immutable）**: `let x = 10;` は後から書き換えられません。変更したい変数にだけ `mut` を付けます（`let mut count = 0;`）。
- **シャドーイング（Shadowing）**: `let value = ...` と同じ名前で宣言し直すと、別の値や別の型（数値 → `String` など）へ作り変えられます。
- **基本型**: 整数 `i32`、小数 `f64`、真偽値 `bool`、文字列スライス `&str`、異なる型をまとめるタプル `(&str, u32)`、固定長の配列 `[i32; 3]`。
- **文と式の区別**: Rust ではブロック `{ ... }` や関数の最後の行に **セミコロン `;` を書かない** と、その評価結果が値として返ります。

#### なぜこの設計？
「どこで値が書き換わるか」を `mut` で明示させることで、意図しない状態の書き換えによるバグを防ぎ、コードを読みやすくするためです。

#### 期待される出力
```text
=== Sample 01: 変数・型・関数と式 ===

[1] 不変と可変
不変な変数 x = 10
変更前の count = 0
変更後の count = 1

[2] シャドーイング
最初の value (i32) = 5
2倍した value (i32) = 10
文字列に変換した value (String) = 値は 10

[3] 基本的なデータ型
整数 (i32): -42
小数 (f64): 3.14
真偽値 (bool): true
文字列スライス (&str): Rust
タプル ((&str, u32)): 名前=田中, 年齢=25
配列 ([i32; 3]): [80, 90, 100]

[4] 関数とブロック式
add(7, 8) = 15
ブロック式で計算した面積 (4 * 5) = 20
```

#### 試してみよう
- `// x = 20;` のコメントを外してコンパイルすると、どんなエラーメッセージが出るか確認してみましょう。

---

### 2. [sample02_control_flow.rs](sample02_control_flow.rs) — 条件分岐とループ

#### 学べるポイント
- **`if` 式**: `let result = if score >= 80 { ... } else { ... };` のように、`if` 自体が値を返します（両方の分岐が同じ型を返す必要があります）。
- **3種類のループ**:
  - `for n in 1..=5`: 範囲やコレクションを安全に反復します（`..=` は終端を含む範囲）。
  - `while`: 条件が真の間繰り返します。
  - `loop`: 明示的に `break` するまで繰り返す無限ループです。`break 値;` でループから値を返せます。
- **`match` 式**: タプル `(n % 3, n % 5)` や範囲パターン `90..=100` を使って分岐でき、**すべてのパターンを網羅しているか（取りこぼしがないか）** をコンパイラがチェックします。

#### なぜこの設計？
`switch` 文のフォールスルー（`break` 忘れ）や条件の書き漏れをコンパイル時に防ぐため、網羅的な `match` 式が用意されています。

#### 期待される出力
```text
=== Sample 02: 条件分岐とループ ===

[1] if 式
点数 85: 合格（優秀）

[2] for ループ
1から5までの合計 = 15

[3] while ループ
カウントダウン: 3
カウントダウン: 2
カウントダウン: 1
スタート！

[4] loop で値を返す
loopが返した値 (counter == 5 のとき counter * 2) = 10

[5] match による FizzBuzz
1〜15: 1, 2, Fizz, 4, Buzz, Fizz, 7, 8, Fizz, Buzz, 11, Fizz, 13, 14, FizzBuzz

[6] match の範囲パターンで成績判定
点数 95 -> 評価: A（素晴らしい）
点数 82 -> 評価: B（良い）
点数 74 -> 評価: C（合格）
点数 60 -> 評価: D（再挑戦）
```

#### 試してみよう
- `grade` 関数の `_ => "D（再挑戦）"` の行を消してコンパイルすると、「全パターンがカバーされていない」とコンパイラが教えてくれるのを確認してみましょう。

---

### 3. [sample03_ownership.rs](sample03_ownership.rs) — 所有権・借用・スライス

#### 学べるポイント
- **`Copy` 型とムーブ（Move）**: `i32` のような単純な型は代入でコピーされますが、`String` のようにヒープメモリを使う型は代入すると **所有権が移動（ムーブ）** し、元の変数は使えなくなります。
- **明示的な複製 `clone()`**: データを複製したいときは `.clone()` を書きます。コストのかかるコピーが見た目で分かります。
- **借用（参照 `&` / `&mut`）**: 所有権を奪わずにデータを貸し出します。読み取り専用の不変参照 `&T` はいくつでも同時に作れますが、書き換え可能な可変参照 `&mut T` は同じタイミングで1つだけに制限されます。
- **文字列スライス `&str`**: 文字列の一部を参照する型です。日本語などのマルチバイト文字を含む UTF-8 文字列では、文字の途中（バイト境界以外）でスライスするとパニックになるため注意が必要です。

#### なぜこの設計？
ガベージコレクタ（GC）なしで、ダングリングポインタや二重解放といったメモリバグを **コンパイル時** にゼロにするための仕組みです。

#### 期待される出力
```text
=== Sample 03: 所有権・借用・スライス ===

[1] Copy 型のコピー
a = 10, b = 10（両方使える）

[2] 所有権のムーブ
ムーブ先の s2 = hello（s1 はもう使えない）

[3] clone() による明示的な複製
s2 = hello, s3 = hello（cloneしたので両方使える）

[4] 不変借用 (&) と可変借用 (&mut)
変更前: "Rust楽しい"（文字数: 7文字）
変更後: "Rust楽しい!"（文字数: 8文字）

[5] 文字列スライス
"Rust 言語を学ぼう" の最初の単語 -> "Rust"
"単一の単語" の最初の単語 -> "単一の単語"
```

#### 試してみよう
- `// println!("s1 = {}", s1);` のコメントを外してコンパイルし、ムーブエラーのメッセージを読んでみましょう。
- `char_count` 内で `s.chars().count()` の代わりに `s.len()` を返すと、日本語文字列でどう値が変わるかも試してみてください。

---

### 4. [sample04_structs_enums.rs](sample04_structs_enums.rs) — 構造体・列挙型・トレイト

#### 学べるポイント
- **構造体（`struct`）と `impl`**: データ構造を `struct` で定義し、関連関数（`Student::new`）やメソッド（`&self` を取る `average`）を `impl` ブロックに書きます。
- **データを持つ列挙型（`enum`）**: `Shape::Circle(f64)` や `Shape::Rectangle { width, height }` のように、選択肢ごとに異なるデータを持たせられます。
- **トレイト（`trait`）とポリモーフィズム**: `Describe` トレイトを `Student` と `Shape` の両方に実装し、`fn print_description(item: &impl Describe)` で共通に扱えます。

#### なぜこの設計？
Rust にはクラス継承がありません。その代わりに「データ（`struct` / `enum`）」と「共通の振る舞い（`trait`）」を分離して組み合わせることで、シンプルで柔軟な設計ができます。

#### 期待される出力
```text
=== Sample 04: 構造体・列挙型・トレイト ===

学生: 田中太郎（受験数: 5回, 平均点: 87.8点）
図形: 円（半径 3.0）-> 面積: 28.27
図形: 長方形（幅 4.0, 高さ 5.0）-> 面積: 20.00
```

#### 試してみよう
- `Shape` に `Triangle { base: f64, height: f64 }` を追加し、`area` と `describe` に対応させてみましょう（実装し忘れた箇所があれば `match` の網羅性チェックが教えてくれます）。

---

### 5. [sample05_error_handling.rs](sample05_error_handling.rs) — エラーハンドリング（`Option` / `Result`）

#### 学べるポイント
- **`Option<T>`**: 値が「ある（`Some(value)`）」か「ない（`None`）」かを表す型です。Rust には `null` が存在しません。
- **`if let` と `unwrap_or`**: 「値があるときだけ処理したい」場合は `if let Some(x) = ...`、デフォルト値を使いたい場合は `.unwrap_or(0)` が便利です。
- **`Result<T, E>`**: 処理が「成功（`Ok(value)`）」か「失敗（`Err(error)`）」かを表す型です。
- **`?` 演算子**: `parse_and_divide` のように、エラーが起きたらその場で `Err` を呼び出し元へ返し、成功なら中の値を取り出して続行できます。

#### なぜこの設計？
「値がないかもしれない」「失敗するかもしれない」という可能性を型として表現し、処理のし忘れ（`NullPointerException` や未捕捉の例外）を防ぐためです。

#### 期待される出力
```text
=== Sample 05: エラーハンドリング (Option / Result) ===

[1] Option<T>（値があるかもしれない）
30 はインデックス 2 にあります
99 は見つかりませんでした
範囲外 nums.get(10) のデフォルト値 = 0

[2] Result<T, E> と ? 演算子
10 ÷ 4 = 2.5
10 ÷ 0 -> エラー: 0で割ることはできません
abc ÷ 2 -> エラー: 'abc' は数値に変換できません
```

#### 試してみよう
- `main` のループに `("15", "xyz")` や `("-6", "2")` を追加して、結果がどう変わるか試してみましょう。

---

### 6. [sample06_collections_iterators.rs](sample06_collections_iterators.rs) — コレクション・クロージャ・イテレータ

#### 学べるポイント
- **`Vec<T>` と `HashMap<K, V>`**: 可変長配列 `Vec` と、キーと値のマップ `HashMap` は Rust で最もよく使う標準コレクションです。
- **クロージャ**: `|&n| n * 2` のようにその場で書ける無名関数で、外側の変数（`threshold`）も自然に参照できます。
- **イテレータチェーン**: `.iter().filter(...).map(...).collect()` とつなげて宣言的にデータを変換・集計できます。
- **`HashMap::entry` パターン**: `*counts.entry(word).or_insert(0) += 1;` と書くことで、キーの初期化と加算を1行で安全に書けます。

#### なぜこの設計？
Rust のイテレータは「ゼロコスト抽象化」と呼ばれ、`for` ループを手書きした場合とほぼ同じ高速な機械語に最適化されつつ、バグの入りにくい読みやすいコードが書けます。

#### 期待される出力
```text
=== Sample 06: コレクション・クロージャ・イテレータ ===

[1] Vec とイテレータ（filter / map / sum）
元の数値リスト: [10, 25, 40, 55, 70, 85, 100]
50 以上の数を2倍した結果: [110, 140, 170, 200]
その合計値: 620

[2] HashMap による単語の出現回数カウント
入力文: "rust is fast and rust is safe and fun"
出現回数ランキング:
  and: 2回
  is: 2回
  rust: 2回
  fast: 1回
  fun: 1回
  safe: 1回
```

#### 試してみよう
- `threshold` を `50` から `30` に変えたり、`.filter` のあとに `.take(2)` を挟んだりして出力の変化を確認してみましょう。
