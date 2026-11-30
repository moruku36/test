# TypeScript 学習用サンプルコード集

TypeScript の基本的な型注釈から型の絞り込み・判別共用体・`Result` 型・コレクションまでを順番に学べる、6つの小さなサンプルプログラム集です（外部パッケージ依存なし、Node.js v22.18+ / v24+ / v26+ の標準 TypeScript 実行対応）。

## ファイル一覧

| No. | ファイル | 学ぶテーマ |
| --- | --- | --- |
| 1 | [sample01_basics.ts](sample01_basics.ts) | `const` / `let`・基本型・タプル・配列・関数と型推論 |
| 2 | [sample02_control_flow.ts](sample02_control_flow.ts) | 条件分岐・三項演算子・`for` / `while` / `for...of`・`switch` |
| 3 | [sample03_type_narrowing.ts](sample03_type_narrowing.ts) | `readonly`・参照の共有とスプレッドコピー・ユニオン型と型の絞り込み |
| 4 | [sample04_interfaces_unions.ts](sample04_interfaces_unions.ts) | `interface`・クラス・判別共用体と `never` 網羅性チェック |
| 5 | [sample05_error_handling.ts](sample05_error_handling.ts) | `undefined`・`?.` / `??`・`Result` 型と `try` / `catch` |
| 6 | [sample06_collections_arrays.ts](sample06_collections_arrays.ts) | 配列メソッドチェーン・`Map`・ジェネリクス |

Node.js が型注釈をそのままストリップして実行できるよう、`enum` やコンストラクタの引数プロパティなどの非消去構文は使わず、[tsconfig.json](tsconfig.json) と [package.json](package.json) の両方で扱いやすい構成にしています。

---

## 実行方法

### 方法 1: Node.js で直接実行する（Node.js v22.18+ / v24+ / v26+）

`typescript-samples` ディレクトリに移動して、`node` で `.ts` ファイルをそのまま実行できます。

```bash
cd typescript-samples
node sample01_basics.ts
node sample02_control_flow.ts
node sample03_type_narrowing.ts
node sample04_interfaces_unions.ts
node sample05_error_handling.ts
node sample06_collections_arrays.ts
```

[package.json](package.json) のスクリプトを使う場合:

```bash
npm run sample01
```

### 方法 2: `tsc` で型チェックや `tsx` で実行する

`typescript` や `tsx` を導入している場合は型チェックや実行ができます。

```bash
cd typescript-samples
npx tsc --noEmit
npx tsx sample01_basics.ts
```

### 方法 3: ローカルに環境がない場合（TypeScript Playground）

公式の [TypeScript Playground](https://www.typescriptlang.org/play/) に各 `.ts` ファイルの内容を貼り付けて **Run** を押すと、ブラウザ上で型チェックと実行ができます。

---

## 各サンプルの解説

### 1. [sample01_basics.ts](sample01_basics.ts) — 変数・基本型・関数と型推論

#### 学べるポイント
- **`const` と `let`**: 再代入しない値は `const`、後から値を変える変数にだけ `let` を使います。
- **型推論と型注釈**: 初期値から型を推論できる場面では省略でき、関数の引数や戻り値には明示的に型を書きます。
- **基本型とタプル・配列**: `number`、`boolean`、`string`、要素数と位置ごとの型を決めるタプル `[string, number]`、配列 `number[]`。
- **関数とアロー関数**: `function add(a: number, b: number): number` とアロー関数 `const multiply = (...) => ...`。

#### なぜこの設計？
実行前に型の食い違いを検出しつつ、すべてに型を書かなくても型推論で簡潔に書けるようにするためです。

#### 期待される出力
```text
=== Sample 01: 変数・基本型・関数と型推論 ===

[1] const と let
再代入できない const base = 10
変更前の count = 0
変更後の count = 1

[2] 型推論と明示的な型注釈
型推論: 型推論された文字列
明示的注釈: 42

[3] 基本的なデータ型
数値 (number, 整数): -42
数値 (number, 小数): 3.14
真偽値 (boolean): true
文字列 (string): TypeScript
タプル ([string, number]): 名前=田中, 年齢=25
配列 (number[]): [80, 90, 100]

[4] 関数とアロー関数
add(7, 8) = 15
multiply(4, 5) = 20
```

#### 試してみよう
- `// base = 20;` のコメントを外して `tsc --noEmit`（または TypeScript Playground）でどんなエラーになるか確認してみましょう。

---

### 2. [sample02_control_flow.ts](sample02_control_flow.ts) — 条件分岐とループ

#### 学べるポイント
- **三項演算子**: `score >= 80 ? "合格（優秀）" : "もう少し"` のように式として分岐結果を得られます。
- **ループ**: カウンタ付き `for`、`while`、配列要素を順番に取り出す `for...of`。
- **`switch` と FizzBuzz / 成績判定**: 条件を上から順に判定する `fizzbuzz` と、複数 `case` をまとめるフォールスルーを使った `grade`。

#### なぜこの設計？
JavaScript と同じ制御構文を保ちながら、配列要素の型（`for (const s of [95, 82, 74, 60])` の `s` が `number`）も自動で推論されます。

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

[4] for...of と FizzBuzz
1〜15: 1, 2, Fizz, 4, Buzz, Fizz, 7, 8, Fizz, Buzz, 11, Fizz, 13, 14, FizzBuzz

[5] switch による成績判定
点数 95 -> 評価: A（素晴らしい）
点数 82 -> 評価: B（良い）
点数 74 -> 評価: C（合格）
点数 60 -> 評価: D（再挑戦）
```

#### 試してみよう
- `fizzbuzz` の上限 `15` を `30` に変えて実行結果がどう伸びるか試してみましょう。

---

### 3. [sample03_type_narrowing.ts](sample03_type_narrowing.ts) — `readonly`・コピー・型の絞り込み

#### 学べるポイント
- **参照の共有とスプレッドコピー**: 配列をそのまま代入すると同じ配列を指しますが、`[...original]` で浅いコピーを作れます。
- **`readonly` と `as const`**: 変更禁止を型で表現し、誤って `.push()` するのをコンパイル時に防ぎます。
- **ユニオン型と型の絞り込み（Type Narrowing）**: `string | number` を `typeof value === "string"` で分岐すると、ブロック内で安全に `.length` や `.toFixed()` を呼べます。

#### なぜこの設計？
動的な値を受け取る JavaScript の柔軟さを残しつつ、分岐後にどの型へ絞られたかをコンパイラが追跡して安全性を保つためです。

#### 期待される出力
```text
=== Sample 03: readonly・コピー・型の絞り込み ===

[1] 配列の参照共有とスプレッドコピー ([...arr])
original (sharedRef経由で変更される): [1, 2, 3, 4]
cloned (独立したコピー): [1, 2, 3]

[2] readonly 配列と as const
fixedNumbers の合計 = 60

[3] 文字列の長さとスライス
変更前: "TS楽しい"（文字数: 5文字）
変更後: "TS楽しい!"（文字数: 6文字）
"TS 型安全を学ぼう" の最初の単語 -> "TS"
"単一の単語" の最初の単語 -> "単一の単語"

[4] ユニオン型と typeof による型の絞り込み
文字列 "hello" (5文字)
数値 12.3
```

#### 試してみよう
- `formatValue` の引数の型を `string | number | boolean` に増やし、`typeof` 分岐を追加してみましょう。

---

### 4. [sample04_interfaces_unions.ts](sample04_interfaces_unions.ts) — `interface`・クラス・判別共用体

#### 学べるポイント
- **`interface` と `class`**: `Describe` インターフェースを `Student` クラスが `implements` して共通のメソッドを保証します。
- **判別共用体（Discriminated Union）**: `kind: "circle"` / `kind: "rectangle"` のタグで図形の種類を表現します。
- **`never` による網羅性チェック**: `switch` の `default` で `const exhaustiveCheck: never = shape;` と書くと、バリアント追加時の分岐漏れをコンパイルエラーで検知できます。

#### なぜこの設計？
Rust のデータ付き `enum` と `match` の網羅性チェックに近い安全性を、TypeScript の型システムだけで実現するためです。

#### 期待される出力
```text
=== Sample 04: interface・クラス・判別共用体 ===

学生: 田中太郎（受験数: 5回, 平均点: 87.8点）
図形: 円（半径 3.0）-> 面積: 28.27
図形: 長方形（幅 4.0, 高さ 5.0）-> 面積: 20.00
```

#### 試してみよう
- `Shape` に `{ kind: "triangle"; base: number; height: number }` を追加して、`area` の `never` チェックが書き漏れを教えてくれることを確認してみましょう。

---

### 5. [sample05_error_handling.ts](sample05_error_handling.ts) — `undefined`・`?.` / `??`・`Result` 型・`try` / `catch`

#### 学べるポイント
- **`number | undefined`**: 見つからない可能性を戻り値の型に含め、`!== undefined` で安全に取り出します。
- **`?.` と `??`**: Optional Chaining（`?.`）で未定義プロパティへのアクセスを避け、Nullish Coalescing（`??`）で `null` / `undefined` のときのデフォルト値を指定します。
- **`Result<T, E>` パターン**: 例外を投げずに `{ ok: true, value }` / `{ ok: false, error }` を返す判別共用体パターンです。
- **`try` / `catch` と `unknown`**: `catch (err: unknown)` で受け取り、`err instanceof Error` で型を絞り込みます。

#### なぜこの設計？
`strict` モードでは `undefined` の見落としを防ぎ、呼び出し側にエラー処理を促す `Result` パターンと標準例外の両方を使い分けられます。

#### 期待される出力
```text
=== Sample 05: エラーハンドリング (undefined / Result / try-catch) ===

[1] undefined と ?. / ??
30 はインデックス 2 にあります
99 は見つかりませんでした
範囲外 nums.at(10) のデフォルト値 = 0
ニックネーム = ゲスト

[2] Result<T, E> 型によるエラーハンドリング
10 ÷ 4 = 2.5
10 ÷ 0 -> エラー: 0で割ることはできません
abc ÷ 2 -> エラー: 'abc' は数値に変換できません

[3] try / catch と unknown 型エラーの絞り込み
JSON 解析エラーを捕捉しました: Expected property name or '}' in JSON at position 1 (line 1 column 2)
```

#### 試してみよう
- `parseAndDivide` に `["10", "  "]`（空白文字列）を渡したとき、なぜエラーとして弾かれるかコードを読んで確かめてみましょう。

---

### 6. [sample06_collections_arrays.ts](sample06_collections_arrays.ts) — 配列メソッド・`Map`・ジェネリクス

#### 学べるポイント
- **メソッドチェーン**: `.filter()`・`.map()`・`.reduce()` をつなげて宣言的に絞り込み・変換・集計を行います。
- **`Map<K, V>`**: キーと値のペアを管理し、エントリの配列化して出現回数降順＋辞書順でソートします。
- **ジェネリック関数**: `firstOrDefault<T>` のように型パラメータ `<T>` を使うと、どんな型の配列でも型安全に共通処理が書けます。

#### なぜこの設計？
`any` に頼らず、配列や `Map` の中身まで型推論を効かせたままデータを変換できるようにするためです。

#### 期待される出力
```text
=== Sample 06: 配列メソッド・Map・ジェネリクス ===

[1] 配列の filter / map / reduce
元の数値リスト: [10, 25, 40, 55, 70, 85, 100]
50 以上の数を2倍した結果: [110, 140, 170, 200]
その合計値: 620
firstOrDefault(doubledLarge, -1) = 110
firstOrDefault([], -1) = -1

[2] Map による単語の出現回数カウント
入力文: "ts is typed and ts is safe and fun"
出現回数ランキング:
  and: 2回
  is: 2回
  ts: 2回
  fun: 1回
  safe: 1回
  typed: 1回
```

#### 試してみよう
- `firstOrDefault(["Rust", "TS"], "None")` のように文字列配列を渡したとき、戻り値の型が `string` になるか確認してみましょう。
