# Java 学習用サンプルコード集

Java の基本構文・参照の挙動から `record`・`interface`・`Optional`・例外処理・Stream API までを順番に学べる、6つの小さなサンプルプログラム集です（Java 17+ 対応、標準ライブラリのみ使用）。

## ファイル一覧

| No. | ファイル | 学ぶテーマ |
| --- | --- | --- |
| 1 | [Sample01Basics.java](Sample01Basics.java) | 変数・`final`・`var`・プリミティブ型と参照型・メソッド |
| 2 | [Sample02ControlFlow.java](Sample02ControlFlow.java) | `if` / 三項演算子・`for` / 拡張 `for`・`while`・`switch` 式 |
| 3 | [Sample03ReferencesMutability.java](Sample03ReferencesMutability.java) | 値渡しと参照・`String` 不変性 vs `StringBuilder`・配列コピー |
| 4 | [Sample04ClassesInterfaces.java](Sample04ClassesInterfaces.java) | クラス・`record`・`interface`・ポリモーフィズム |
| 5 | [Sample05ErrorHandling.java](Sample05ErrorHandling.java) | `Optional<T>` と 例外処理（`try` / `catch` / `finally`） |
| 6 | [Sample06CollectionsStreams.java](Sample06CollectionsStreams.java) | `List`・`Map`・ラムダ式・Stream API |

---

## 実行方法

`record`、`switch` 式、`.toList()` を使っているため、**JDK 17 以降** が必要です。

### 方法 1: ソースファイルを直接実行する（JDK 11+）

1つのファイルにネストされたクラス・レコードだけを含めているため、`javac` を手動で叩かずにそのまま実行できます。

```bash
cd java-samples
java Sample01Basics.java
java Sample02ControlFlow.java
java Sample03ReferencesMutability.java
java Sample04ClassesInterfaces.java
java Sample05ErrorHandling.java
java Sample06CollectionsStreams.java
```

### 方法 2: `javac` でコンパイルしてから実行する

出力先を `-d out` にすると、`.class` ファイルでディレクトリを汚さずに実行できます。

```bash
cd java-samples
javac -encoding UTF-8 -d out *.java
java -cp out Sample01Basics
```

### 方法 3: ローカルに JDK がない場合（ブラウザ実行）

公式の [Java Playground (dev.java)](https://dev.java/playground/) や [Programiz Java Online Compiler](https://www.programiz.com/java-programming/online-compiler/) などのオンライン実行環境に各ファイルを貼り付けて実行できます（標準ライブラリのみ使用）。

---

## 各サンプルの解説

### 1. [Sample01Basics.java](Sample01Basics.java) — 変数・型・メソッド

#### 学べるポイント
- **`final` と `var`**: `final` を付けると再代入不可の定数になります。`var` を使うとローカル変数の型を右辺から推論できます（Java 10+）。
- **プリミティブ型と参照型**: `int` / `double` / `boolean` は値そのものを持ち、`String` / `int[]` はオブジェクトへの参照を持ちます。

#### なぜこの設計？
プリミティブ型によるメモリ効率と、静的型付け＋`var` の読みやすさを両立するためです。

#### 期待される出力
```text
=== Sample 01: 変数・型・メソッド ===

[1] final と 変数
final int base = 10, 変更前の count = 0
変更後の count = 1

[2] var による型推論
var で型推論された文字列

[3] 基本的なデータ型
整数 (int): -42
小数 (double): 3.14
真偽値 (boolean): true
文字列 (String): Java
配列 (int[]): [80, 90, 100]

[4] メソッドの呼び出し
add(7, 8) = 15
```

#### 試してみよう
- `// base = 20;` のコメントを外してコンパイルエラーの内容を確認してみましょう。

---

### 2. [Sample02ControlFlow.java](Sample02ControlFlow.java) — 条件分岐とループ

#### 学べるポイント
- **`switch` 式（`->` 記法）**: `switch (score / 10) { case 10, 9 -> ... }` のように書くと `break` 不要で値を返せます（Java 14+）。
- **ループ**: 通常の `for`、`while`、配列・コレクション要素を取り出す拡張 `for`（`for (int s : ...)`）。

#### なぜこの設計？
従来の `switch` 文の `break` 漏れを防ぎ、条件に応じた値の選択をコンパクトに書けるようにするためです。

#### 期待される出力
```text
=== Sample 02: 条件分岐とループ ===

[1] 三項演算子
点数 85: 合格（優秀）

[2] for ループ
1から5までの合計 = 15

[3] while ループ
カウントダウン: 3
カウントダウン: 2
カウントダウン: 1
スタート！

[4] FizzBuzz (1〜15)
1〜15: 1, 2, Fizz, 4, Buzz, Fizz, 7, 8, Fizz, Buzz, 11, Fizz, 13, 14, FizzBuzz

[5] switch 式による成績判定
点数 95 -> 評価: A（素晴らしい）
点数 82 -> 評価: B（良い）
点数 74 -> 評価: C（合格）
点数 60 -> 評価: D（再挑戦）
```

#### 試してみよう
- `grade` の `default` 分岐を消すと、式としての網羅性が足りずコンパイルエラーになることを確認してみましょう。

---

### 3. [Sample03ReferencesMutability.java](Sample03ReferencesMutability.java) — 参照共有・`String` 不変性・配列コピー

#### 学べるポイント
- **配列の参照共有と `Arrays.copyOf()`**: `shared = orig` は同じ配列を指します。別コピーを作るには `Arrays.copyOf` を使います。
- **`String` の比較は `equals()`**: `==` は参照先（アドレス）の比較になるため、文字列の内容を比較するときは `s1.equals(s2)` を使います。
- **`String` vs `StringBuilder`**: `String` は不変なため、頻繁に書き換える場合は可変な `StringBuilder` を使います。

#### なぜこの設計？
`String` を不変にすることでセキュリティやスレッド安全性を高めつつ、必要なときだけ可変バッファを使えるようにするためです。

#### 期待される出力
```text
=== Sample 03: 参照共有・String不変性・配列コピー ===

[1] プリミティブ型 (int) の値コピー
a = 10, b = 15（元の a は変わらない）

[2] 配列の参照共有と Arrays.copyOf()
orig (shared経由で変更される): [99, 2, 3]
copied (独立したコピー): [1, 2, 3]

[3] String の比較 (equals)
s1.equals(s2) = true（内容比較には equals を使う）

[4] StringBuilder による可変文字列操作
変更前: "Java楽しい"（文字数: 7文字）
変更後: "Java楽しい!"（文字数: 8文字）

[5] 文字列の切り出し (substring)
"Java 基礎を学ぼう" の最初の単語 -> "Java"
"単一の単語" の最初の単語 -> "単一の単語"
```

#### 試してみよう
- `s1 == s2` を出力してみると `false` になる理由を `equals` と見比べて確認してみましょう。

---

### 4. [Sample04ClassesInterfaces.java](Sample04ClassesInterfaces.java) — クラス・`record`・`interface`

#### 学べるポイント
- **カプセル化とクラス**: `private final` フィールドとメソッドを持つ `Student` クラスでデータと計算ロジックをまとめます。
- **`record`（Java 16+）**: `record Circle(double radius)` と書くだけで不変データクラスのコンストラクタやアクセサを自動生成できます。
- **`interface` とポリモーフィズム**: `Student` も `Shape` も `Describe` を実装しているため、`printDescription(Describe item)` で統一的に扱えます。

#### なぜこの設計？
データ運搬用の単純なクラスに毎回ボイラープレートを書く手間を減らし、契約（`interface`）ベースで疎結合に設計するためです。

#### 期待される出力
```text
=== Sample 04: クラス・record・interface ===

学生: 田中太郎（受験数: 5回, 平均点: 87.8点）
図形: 円（半径 3.0）-> 面積: 28.27
図形: 長方形（幅 4.0, 高さ 5.0）-> 面積: 20.00
```

#### 試してみよう
- `record Triangle(double base, double height) implements Shape` を追加して、`printDescription` で表示してみましょう。

---

### 5. [Sample05ErrorHandling.java](Sample05ErrorHandling.java) — `Optional<T>` と 例外処理

#### 学べるポイント
- **`Optional<T>`**: `null` を直接返す代わりに `Optional.of(...)` / `Optional.empty()` を返し、`ifPresentOrElse` や `orElse(0)` で安全に扱います。
- **`try` / `catch` / `finally`**: 複数の例外型を `IllegalArgumentException | ArithmeticException` のようにまとめて捕捉でき、`finally` で必ず後処理を実行できます。

#### なぜこの設計？
呼び出し元に「値がない可能性（`Optional`）」を明示して `NullPointerException` を防ぎ、異常系を例外機構で分離するためです。

#### 期待される出力
```text
=== Sample 05: エラーハンドリング (Optional / 例外) ===

[1] Optional<T>（値があるかもしれない）
30 はインデックス 2 にあります
99 は見つかりませんでした
範囲外 getAt(nums, 10) のデフォルト値 = 0

[2] try / catch / finally による例外処理
10 ÷ 4 = 2.5
  (10, 4) のチェック完了
10 ÷ 0 -> エラー: 0で割ることはできません
  (10, 0) のチェック完了
abc ÷ 2 -> エラー: 'abc' は数値に変換できません
  (abc, 2) のチェック完了
```

#### 試してみよう
- `cases` に `{"12", "3"}` や `{"", "2"}` を追加して動きを確かめてみましょう。

---

### 6. [Sample06CollectionsStreams.java](Sample06CollectionsStreams.java) — `List`・`Map`・Stream API

#### 学べるポイント
- **Stream API**: `.stream().filter(...).map(...).toList()` のパイプラインでデータを変換し、`.mapToInt(Integer::intValue).sum()` で集計します。
- **`Map.merge()` とソート**: `counts.merge(word, 1, Integer::sum)` で単語カウントを簡潔に書け、コンパレータで回数降順＋辞書順に並べ替えられます。

#### なぜこの設計？
ループや条件分岐の記述量を減らし、変換の意図（フィルタ → 変換 → 集計）を宣言的に表現するためです。

#### 期待される出力
```text
=== Sample 06: List・Map・Stream API ===

[1] List と Stream API
元の数値リスト: [10, 25, 40, 55, 70, 85, 100]
50 以上の数を2倍した結果: [110, 140, 170, 200]
その合計値: 620

[2] Map による単語の出現回数カウント
入力文: "java is typed and java is fast and fun"
出現回数ランキング:
  and: 2回
  is: 2回
  java: 2回
  fast: 1回
  fun: 1回
  typed: 1回
```

#### 試してみよう
- `threshold` を `50` から `30` に変えたり、`.sorted()` をパイプラインに挟んだりして結果を比較してみましょう。
