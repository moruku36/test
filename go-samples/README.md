# Go 学習用サンプルコード集

Go の変数・短縮宣言からポインタ・構造体とインターフェース・エラーハンドリング・Goroutine と Channel までを順番に学べる、6つの小さなサンプルプログラム集です（Go 1.21+ 対応、標準ライブラリのみ使用）。

## ファイル一覧

| No. | ファイル | 学ぶテーマ |
| --- | --- | --- |
| 1 | [sample01_basics/main.go](sample01_basics/main.go) | 変数・`:=`・定数・基本型・複数戻り値関数 |
| 2 | [sample02_control_flow/main.go](sample02_control_flow/main.go) | 初期化付き `if`・`for`・`switch`（FizzBuzz・成績判定） |
| 3 | [sample03_pointers_slices/main.go](sample03_pointers_slices/main.go) | 値渡しとポインタ・スライス共有と `copy`・`rune` 文字数 |
| 4 | [sample04_structs_interfaces/main.go](sample04_structs_interfaces/main.go) | 構造体・メソッド・暗黙的インターフェース |
| 5 | [sample05_error_handling/main.go](sample05_error_handling/main.go) | `(値, bool)`・`(値, error)`・`errors.Is`・`defer` |
| 6 | [sample06_maps_goroutines/main.go](sample06_maps_goroutines/main.go) | `map`・クロージャ・Goroutine と Channel |

Go では 1 つのディレクトリに複数の `main()` を置くとコンパイルエラーになるため、[go.mod](go.mod) の配下にサンプルごとのサブディレクトリを用意しています。

---

## 実行方法

### 方法 1: Go CLI で実行する

`go-samples` ディレクトリに移動して、実行したいパッケージを指定します。

```bash
cd go-samples
go run ./sample01_basics
go run ./sample02_control_flow
go run ./sample03_pointers_slices
go run ./sample04_structs_interfaces
go run ./sample05_error_handling
go run ./sample06_maps_goroutines
```

全サンプルのビルド・静的チェックをまとめて行う場合:

```bash
go build ./...
go vet ./...
```

### 方法 2: ローカルに Go がない場合（Go Playground）

公式の [The Go Playground](https://go.dev/play/) に各 `main.go` の中身を貼り付けて **Run** を押すだけでブラウザ上で実行できます（標準ライブラリのみ使用）。

---

## 各サンプルの解説

### 1. [sample01_basics/main.go](sample01_basics/main.go) — 変数・基本型・複数戻り値関数

#### 学べるポイント
- **`var` と `:=` と `const`**: 関数内では型推論付きの短縮宣言 `count := 0` がよく使われます。
- **配列とスライス**: 要素数が型に含まれる固定長配列 `[3]int` と、実務でよく使う可変長スライス `[]int`。
- **複数戻り値関数**: `divmod(17, 5)` のように 1 つの関数から複数の値をそのまま返せます。

#### なぜこの設計？
「エラーや追加情報を第2戻り値で返す」という Go 独自のシンプルな関数設計の土台になるためです。

#### 期待される出力
```text
=== Sample 01: 変数・基本型・複数戻り値関数 ===

[1] var・:=・const
x = 10, 変更前の count = 0
変更後の count = 1, 定数 AppLanguage = Go

[2] 基本的なデータ型
整数 (int): -42
小数 (float64): 3.14
真偽値 (bool): true
文字列 (string): Go
配列 ([3]int): [80 90 100]
スライス ([]int): [10 20 30]

[3] 関数と複数戻り値
add(7, 8) = 15
divmod(17, 5) -> 商 = 3, 余り = 2
```

#### 試してみよう
- `divmod` の戻り値のうち余りだけを捨てたいとき、ブランク識別子 `q, _ := divmod(17, 5)` を使ってみましょう。

---

### 2. [sample02_control_flow/main.go](sample02_control_flow/main.go) — 条件分岐とループ

#### 学べるポイント
- **初期化付き `if`**: `if score := 85; score >= 80` のように、判定にしか使わない変数のスコープを `if/else` 内に限定できます。
- **`for` への統一**: Go には `while` キーワードがなく、`for countdown > 0` や無限ループ `for { ... break }` をすべて `for` で書きます。
- **条件式なし `switch`**: `switch { case n%15 == 0: ... }` と書くと `if / else if` より読みやすく、Go では各 `case` の末尾に暗黙の `break` が入ります。

#### なぜこの設計？
キーワード数を減らして言語仕様を小さく保ち、`break` 忘れによるフォールスルーバグを防ぐためです。

#### 期待される出力
```text
=== Sample 02: 条件分岐とループ ===

[1] 初期化付き if
点数 85: 合格（優秀）

[2] 標準的な for ループ
1から5までの合計 = 15

[3] while スタイルの for
カウントダウン: 3
カウントダウン: 2
カウントダウン: 1
スタート！

[4] break によるループ終了
counter == 5 で break した値 (counter * 2) = 10

[5] switch による FizzBuzz
1〜15: 1, 2, Fizz, 4, Buzz, Fizz, 7, 8, Fizz, Buzz, 11, Fizz, 13, 14, FizzBuzz

[6] switch による成績判定
点数 95 -> 評価: A（素晴らしい）
点数 82 -> 評価: B（良い）
点数 74 -> 評価: C（合格）
点数 60 -> 評価: D（再挑戦）
```

#### 試してみよう
- `grade` で `fallthrough` を使わずに 1 つの `case` に複数値を並べる書き方（`case 95, 100:`）も試してみましょう。

---

### 3. [sample03_pointers_slices/main.go](sample03_pointers_slices/main.go) — ポインタ・スライス・`rune`

#### 学べるポイント
- **値渡しとポインタ (`*T` / `&x`)**: Go の関数引数は値コピーですが、ポインタ `&message` を渡すと元の変数を書き換えられます。
- **スライスの参照共有と `copy()`**: `shared := orig` は同じ基底配列を参照します。独立した複製を作るには `make` して `copy(copied, orig)` します。
- **バイト数と `rune` 数**: 日本語を含む文字列では `len(s)` が UTF-8 のバイト数を返すため、文字数を数えるときは `utf8.RuneCountInString(s)` を使います。

#### なぜこの設計？
値のコピーとポインタ経由の変更をコード上で明確に見分けられるようにし、UTF-8 文字列をバイト列として高速に扱えるようにするためです。

#### 期待される出力
```text
=== Sample 03: ポインタ・スライス・rune ===

[1] 値コピー (int)
a = 10, b = 15（元の a は変わらない）

[2] ポインタと UTF-8 文字数 (len vs RuneCountInString)
変更前: "Go楽しい"（バイト数: 11, 文字数: 5文字）
変更後: "Go楽しい!"（バイト数: 12, 文字数: 6文字）

[3] スライスの参照共有と copy()
orig (shared経由で変更される): [99 2 3]
copied (独立したコピー): [1 2 3]

[4] 文字列スライス
"Go 言語を学ぼう" の最初の単語 -> "Go"
"単一の単語" の最初の単語 -> "単一の単語"
```

#### 試してみよう
- `appendExclamation` を値渡し `(s string)` に変えたとき、呼び出し元の `message` が変わるかどうか確かめてみましょう。

---

### 4. [sample04_structs_interfaces/main.go](sample04_structs_interfaces/main.go) — 構造体・メソッド・インターフェース

#### 学べるポイント
- **構造体とメソッドレシーバ**: `func (s Student) Describe() string` のように構造体にメソッドを生やせます。
- **暗黙的インターフェース**: Go には `implements` キーワードがありません。`Describer` が要求する `Describe() string` メソッドを持っていれば自動的に満たします。

#### なぜこの設計？
インターフェースの定義側と実装側を疎結合に保ち、後から新しい共通インターフェースを切り出しやすくするためです。

#### 期待される出力
```text
=== Sample 04: 構造体・メソッド・インターフェース ===

学生: 田中太郎（受験数: 5回, 平均点: 87.8点）
図形: 円（半径 3.0）-> 面積: 28.27
図形: 長方形（幅 4.0, 高さ 5.0）-> 面積: 20.00
```

#### 試してみよう
- `Triangle` 構造体を追加して `Describe() string` メソッドを実装し、`printDescription` にそのまま渡してみましょう。

---

### 5. [sample05_error_handling/main.go](sample05_error_handling/main.go) — エラーハンドリングと `defer`

#### 学べるポイント
- **`(値, bool)` パターン**: 検索結果の有無を `if idx, ok := findIndex(...); ok` のように受け取ります。
- **`(値, error)` と `errors.Is`**: 例外を投げず、エラーを通常の戻り値として返し、`errors.Is(err, ErrDivideByZero)` で原因を判定します。
- **`defer`**: 関数から抜ける直前に必ず実行したい後処理（リソース解放など）を登録できます。

#### なぜこの設計？
エラーが起こり得る箇所と正常処理の分岐を隠さずに明示し、クリーンアップ処理の書き忘れを防ぐためです。

#### 期待される出力
```text
=== Sample 05: エラーハンドリング (error / errors.Is / defer) ===

[1] (値, bool) パターン
30 はインデックス 2 にあります
99 は見つかりませんでした

[2] (値, error) と errors.Is
10 ÷ 4 = 2.5
10 ÷ 0 -> エラー: 0で割ることはできません（ErrDivideByZero を errors.Is で検知）
abc ÷ 2 -> エラー: 'abc' は数値に変換できません: strconv.ParseFloat: parsing "abc": invalid syntax

[3] defer による後処理
deferDemo 開始
deferDemo 処理中
  defer: 関数の終了直前に必ず実行されます
```

#### 試してみよう
- `deferDemo` の中に複数の `defer` 文を書いたとき、どの順番（後入れ先出し / LIFO）で実行されるか試してみましょう。

---

### 6. [sample06_maps_goroutines/main.go](sample06_maps_goroutines/main.go) — `map`・クロージャ・Goroutine と Channel

#### 学べるポイント
- **`map[string]int` と `sort.Slice`**: `counts[word]++` だけでゼロ値 `0` からカウントでき、`sort.Slice` で決まった順序に並べ替えられます。
- **クロージャ**: 外側の変数 `threshold` を参照する関数リテラル `func(n int) ...` を書けます。
- **Goroutine と Channel**: `go func() { ... }()` で軽量スレッドを起動し、`chan int` を通じて安全に値を受け渡して `close(ch)` で終了を通知します。

#### なぜこの設計？
メモリを共有してロックする代わりに「通信（Channel）によってメモリを共有する」ことで、並行処理をシンプルに書けるようにするためです。

#### 期待される出力
```text
=== Sample 06: map・クロージャ・GoroutineとChannel ===

[1] スライスとクロージャ
元の数値リスト: [10 25 40 55 70 85 100]
50 以上の数を2倍した結果: [110 140 170 200]
その合計値: 620

[2] map による単語の出現回数カウント
入力文: "go is fast and go is simple and fun"
出現回数ランキング:
  and: 2回
  go: 2回
  is: 2回
  fast: 1回
  fun: 1回
  simple: 1回

[3] Goroutine と Channel
Goroutineから受信した2乗値: [1 4 9 16]
```

#### 試してみよう
- Goroutine のループ上限 `4` を `6` に変えて、受信される 2 乗値のスライスが増えるのを確認してみましょう。
