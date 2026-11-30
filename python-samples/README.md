# Python 学習用サンプルコード集

Python の基本文法・型ヒントから参照とコピー・`@dataclass`・例外処理・内包表記までを順番に学べる、6つの小さなサンプルプログラム集です（Python 3.10+ 対応、標準ライブラリのみ使用）。

## ファイル一覧

| No. | ファイル | 学ぶテーマ |
| --- | --- | --- |
| 1 | [sample01_basics.py](sample01_basics.py) | 変数・型ヒント・基本型・関数・f-string |
| 2 | [sample02_control_flow.py](sample02_control_flow.py) | 条件分岐・ループ・`match` 文 |
| 3 | [sample03_references_mutability.py](sample03_references_mutability.py) | イミュータブル／ミュータブル・参照共有・コピー・スライス |
| 4 | [sample04_classes_dataclasses.py](sample04_classes_dataclasses.py) | クラス・`@dataclass`・`Protocol` |
| 5 | [sample05_error_handling.py](sample05_error_handling.py) | `None`（`T \| None`）と例外処理（`try` / `except` / `else` / `finally`） |
| 6 | [sample06_collections_comprehensions.py](sample06_collections_comprehensions.py) | リスト内包表記・ジェネレータ・辞書・`Counter` |

---

## 実行方法

`match` 文や `int | None` の記述を使っているため、**Python 3.10 以降** が必要です。

### 方法 1: ローカルの Python で実行する

macOS / Linux:

```bash
cd python-samples
python3 sample01_basics.py
python3 sample02_control_flow.py
python3 sample03_references_mutability.py
python3 sample04_classes_dataclasses.py
python3 sample05_error_handling.py
python3 sample06_collections_comprehensions.py
```

Windows (PowerShell):

```powershell
cd python-samples
py sample01_basics.py
```

### 方法 2: ローカルに Python がない場合（ブラウザ実行）

手元に Python 3.10+ をインストールしていない場合は、ブラウザ上で動かせるオンライン環境（[Programiz Python Online Compiler](https://www.programiz.com/python-programming/online-compiler/) など）にコードを貼り付けて実行できます（標準ライブラリのみ使用）。

---

## 各サンプルの解説

### 1. [sample01_basics.py](sample01_basics.py) — 変数・型ヒント・基本型・関数

#### 学べるポイント
- **型ヒント（Type Hints）**: `x: int = 10` や `def add(a: int, b: int) -> int:` のように型を明記でき、エディタ補完や静的型チェックに役立ちます。
- **基本型**: `int`、`float`、`bool`、`str`、`tuple[str, int]`、`list[int]`。
- **f-string**: `f"値 = {x}"` のように文字列の中へ自然に値を埋め込めます。
- **デフォルト引数**: `greeting: str = "こんにちは"` のように省略時の既定値を指定できます。

#### なぜこの設計？
動的型付けの書きやすさを保ちつつ、型ヒントで関数の入出力を自己文書化できるようにするためです。

#### 期待される出力
```text
=== Sample 01: 変数・型ヒント・基本型・関数 ===

[1] 変数と再代入
最初の x = 10
変更前の count = 0
変更後の count = 1

[2] 基本的なデータ型
整数 (int): -42
小数 (float): 3.14
真偽値 (bool): True
文字列 (str): Python
タプル (tuple[str, int]): 名前=田中, 年齢=25
リスト (list[int]): [80, 90, 100]

[3] 関数とデフォルト引数
add(7, 8) = 15
こんにちは、佐藤さん！
こんばんは、鈴木さん！
```

#### 試してみよう
- `greet` にキーワード引数で `greet(greeting="おはよう", name="高橋")` のように順番を変えて渡してみましょう。

---

### 2. [sample02_control_flow.py](sample02_control_flow.py) — 条件分岐とループ

#### 学べるポイント
- **条件式**: `"合格（優秀）" if score >= 80 else "もう少し"` で簡潔に条件分岐の値を決められます。
- **`for` と `range()`**: `range(1, 6)` は `1` から `5` まで（終端を含まない）を生成します。
- **`match` 文（Python 3.10+）**: タプル `(n % 3, n % 5)` のパターンマッチや、`case s if s >= 90:` のようなガード条件が書けます。

#### なぜこの設計？
`if`/`elif` の長い連鎖をスッキリ書き直せる構造的パターンマッチングが Python 3.10 から導入されました。

#### 期待される出力
```text
=== Sample 02: 条件分岐とループ ===

[1] 条件式
点数 85: 合格（優秀）

[2] for ループ
1から5までの合計 = 15

[3] while ループ
カウントダウン: 3
カウントダウン: 2
カウントダウン: 1
スタート！

[4] break によるループ終了
counter == 5 で break した値 (counter * 2) = 10

[5] match による FizzBuzz
1〜15: 1, 2, Fizz, 4, Buzz, Fizz, 7, 8, Fizz, Buzz, 11, Fizz, 13, 14, FizzBuzz

[6] match のガード条件で成績判定
点数 95 -> 評価: A（素晴らしい）
点数 82 -> 評価: B（良い）
点数 74 -> 評価: C（合格）
点数 60 -> 評価: D（再挑戦）
```

#### 試してみよう
- `for n in range(1, 16)` を `range(1, 31)` に変えて FizzBuzz の続きを出してみましょう。

---

### 3. [sample03_references_mutability.py](sample03_references_mutability.py) — 参照共有・コピー・スライス

#### 学べるポイント
- **イミュータブル vs ミュータブル**: `int` や `str` は書き換え不可ですが、`list` は可変（ミュータブル）なため、`alias = orig` と代入すると同じリストを共有してしまいます。
- **浅いコピーと深いコピー**: 1階層の複製は `.copy()`、ネストしたリストまで完全に切り離したいときは `copy.deepcopy()` を使います。
- **スライス**: `nums[1:4]` で範囲切り出し、`nums[::-1]` で逆順のコピーを作れます。
- **ミュータブルデフォルト引数の罠**: `items: list[str] = []` は全呼び出しで同じリストが共有されてしまうため、`None` を受けて関数内で初期化する書き方が安全です。

#### なぜこの設計？
Python の変数は箱ではなく「オブジェクトへの名札（参照）」であるため、参照の共有とコピーを意識するとバグを防げます。

#### 期待される出力
```text
=== Sample 03: 参照共有・コピー・スライス ===

[1] イミュータブル型 (int)
a = 10, b = 15（元の a は変わらない）

[2] ミュータブル型 (list) の参照共有と .copy()
orig (alias経由で変更される): [1, 2, 3, 4]
copied (影響を受けない): [1, 2, 3]

[3] 浅いコピー vs copy.deepcopy()
shallow (内側のリストは共有される): [[1, 2, 99], [3, 4]]
deep (内側まで完全に独立): [[1, 2], [3, 4]]

[4] 文字列（イミュータブル）とスライス
変更前: "Python楽しい"（文字数: 9文字）
変更後: "Python楽しい!"（文字数: 10文字）
nums[1:4] = [20, 30, 40]
nums[::-1] = [50, 40, 30, 20, 10]
"Python 基礎を学ぼう" の最初の単語 -> "Python"
"単一の単語" の最初の単語 -> "単一の単語"

[5] ミュータブルデフォルト引数を避ける
1回目: ['apple']
2回目: ['banana']
```

#### 試してみよう
- `append_item` の引数をわざと `items: list[str] = []` に書き換えると、2回目の呼び出し結果がどう変化するか確認してみましょう。

---

### 4. [sample04_classes_dataclasses.py](sample04_classes_dataclasses.py) — クラス・`@dataclass`・`Protocol`

#### 学べるポイント
- **`@dataclass`**: `__init__` や `__repr__` などの定型コードを自動生成して、データ中心のクラスを簡潔に書けます。
- **`Protocol`（構造的部分型）**: 継承しなくても `describe(self) -> str` メソッドを持っていれば `Describe` 型として受け入れられます（静的型チェック対応のダックタイピング）。

#### なぜこの設計？
ボイラープレートを減らしつつ、継承関係に縛られない柔軟なポリモーフィズムを実現するためです。

#### 期待される出力
```text
=== Sample 04: クラス・@dataclass・Protocol ===

学生: 田中太郎（受験数: 5回, 平均点: 87.8点）
図形: 円（半径 3.0）-> 面積: 28.27
図形: 長方形（幅 4.0, 高さ 5.0）-> 面積: 20.00
```

#### 試してみよう
- `Triangle` の `@dataclass` を追加し、`area()` と `describe()` を実装して `print_description` に渡してみましょう。

---

### 5. [sample05_error_handling.py](sample05_error_handling.py) — `None` と例外処理

#### 学べるポイント
- **`int | None` と `is not None`**: 値が見つからないことを `None` で表し、`is not None` で安全に判定します。
- **`try` / `except` / `else` / `finally`**:
  - `except`: エラー時の処理
  - `else`: 例外が出なかったときだけの処理
  - `finally`: 成功・失敗にかかわらず必ず最後に実行する後処理
- **例外の連鎖（`raise ... from exc`）**: 元の原因を保ったまま、分かりやすいエラーメッセージに変換できます。

#### なぜこの設計？
正常系の流れとエラー時の処理を分離して読みやすくし、後処理を確実に実行するためです。

#### 期待される出力
```text
=== Sample 05: エラーハンドリング (None / 例外) ===

[1] int | None（値があるかもしれない）
30 はインデックス 2 にあります
99 は見つかりませんでした
範囲外 nums[10] のデフォルト値 = 0

[2] try / except / else / finally による例外処理
10 ÷ 4 = 2.5
  (10, 4) のチェック完了
10 ÷ 0 -> エラー: 0で割ることはできません
  (10, 0) のチェック完了
abc ÷ 2 -> エラー: 'abc' は数値に変換できません
  (abc, 2) のチェック完了
```

#### 試してみよう
- `[("10", "4"), ("10", "0"), ("abc", "2")]` に `("9", "3")` や `("", "2")` を追加して実行してみましょう。

---

### 6. [sample06_collections_comprehensions.py](sample06_collections_comprehensions.py) — 内包表記・辞書・`Counter`

#### 学べるポイント
- **リスト内包表記とジェネレータ式**: `[n * 2 for n in numbers if n >= threshold]` でフィルタと変換を1行で書けます。`sum(...)` の中では角括弧なしのジェネレータ式が使え、余分なリストを作らずに集計できます。
- **`dict.get(word, 0)` と `sorted()`**: `key=lambda item: (-item[1], item[0])` で「回数降順 → 単語昇順」に並べ替えます。
- **`collections.Counter`**: 標準ライブラリの専用クラスで出現回数集計と上位取得（`most_common`）が簡単に行えます。

#### なぜこの設計？
ループや一時変数を減らして「何を集めたいか」を直感的に読み取れるようにするためです。

#### 期待される出力
```text
=== Sample 06: 内包表記・辞書・Counter ===

[1] リスト内包表記と sum(ジェネレータ式)
元の数値リスト: [10, 25, 40, 55, 70, 85, 100]
50 以上の数を2倍した結果: [110, 140, 170, 200]
その合計値: 620

[2] 辞書 (dict) と Counter による単語カウント
入力文: "python is clean and python is fun and easy"
出現回数ランキング:
  and: 2回
  is: 2回
  python: 2回
  clean: 1回
  easy: 1回
  fun: 1回
Counter.most_common(3): [('python', 2), ('is', 2), ('and', 2)]
```

#### 試してみよう
- `text` に自分の好きな英文を入れて、出現回数ランキングがどう変わるか試してみましょう。
