# test

[English](README.md) | [日本語](README.ja.md)

コードやツール、作業手順を試すためのテスト環境（サンドボックス）です。製品やライブラリではないため、ファイルは予告なく変更したり、壊れたり、削除されたりすることがあります。

このリポジトリは公開されています。認証情報や個人情報など、公開してはいけないものはコミットしないでください。

## ファイル一覧

各言語の学習用サンプルコード集（各ディレクトリ内の `README.md` に詳しい解説と期待される出力があります）：

| ディレクトリ | 内容 | 状態 |
| --- | --- | --- |
| [rust-samples/](rust-samples/README.md) | Rustの学習用サンプルコード1〜6と解説 | 実装済みです。[Cargo.toml](rust-samples/Cargo.toml) と詳しい解説を含みます |
| [python-samples/](python-samples/README.md) | Pythonの学習用サンプルコード1〜6と解説 | 実装済みです（Python 3.10+、標準ライブラリのみ） |
| [typescript-samples/](typescript-samples/README.md) | TypeScriptの学習用サンプルコード1〜6と解説 | 実装済みです。[package.json](typescript-samples/package.json) / [tsconfig.json](typescript-samples/tsconfig.json) を含みます |
| [go-samples/](go-samples/README.md) | Goの学習用サンプルコード1〜6と解説 | 実装済みです。[go.mod](go-samples/go.mod) とサブディレクトリ構成です |
| [java-samples/](java-samples/README.md) | Javaの学習用サンプルコード1〜6と解説 | 実装済みです（Java 17+、標準ライブラリのみ） |

### その他の単体ファイル

| ファイル | 内容 | 状態 |
| --- | --- | --- |
| [test.go](test.go) | Goの練習問題1〜6 | 問題文のコメントは残っていますが、実装済みです |
| [Test.java](Test.java) | Javaの練習問題1〜8 | 未解答です。各メソッドは仮の値を返します |
| [AnswerJava.java](AnswerJava.java) | Java練習問題の解答例 | 実装済みです |
| [AnswerJava.class](AnswerJava.class)、[AnswerJava$Student.class](AnswerJava$Student.class) | Javaのコンパイル結果 | ビルド生成物がリポジトリに含まれています |
| [test.js](test.js) | 2つの日付の間の日数を返す関数 | 関数の定義のみで、実行しても何も出力しません |
| [test.py](test.py) | Two Sumの解答 | `List` がインポートされていないため、Python 3.13以前では `NameError` になります |
| [azuredeploy.json](azuredeploy.json) | Azure Resource Managerテンプレート | 空のテンプレートで、リソースは定義していません |

コメントとプログラムの出力は日本語です。

## 実行方法

### 学習用サンプルコード集（`*-samples/`）

Rust（詳細は [rust-samples/README.md](rust-samples/README.md)）:

```bash
cd rust-samples
cargo run --bin sample01_basics
```

Python（Python 3.10+。詳細は [python-samples/README.md](python-samples/README.md)）:

```bash
cd python-samples
python3 sample01_basics.py   # Windows では py sample01_basics.py
```

TypeScript（Node.js v22.18+ / v24+ / v26+ または `tsx`。詳細は [typescript-samples/README.md](typescript-samples/README.md)）:

```bash
cd typescript-samples
node sample01_basics.ts
```

Go（Go 1.21+。詳細は [go-samples/README.md](go-samples/README.md)）:

```bash
cd go-samples
go run ./sample01_basics
```

Java（JDK 17+。詳細は [java-samples/README.md](java-samples/README.md)）:

```bash
cd java-samples
java Sample01Basics.java
```

### 単体ファイル（ルート直下）

Go:

```bash
go run test.go
```

Java（JDKが必要です）。`-d out` を指定すると、コミット済みのクラスファイルを上書きしません。

```bash
javac -encoding UTF-8 -d out Test.java
java -cp out Test
```

```bash
javac -encoding UTF-8 -d out AnswerJava.java
java -cp out AnswerJava
```

自動テストやCIはありません。各プログラムが出力する期待値（各ディレクトリ内の `README.md` を参照）と実際の結果を見比べて確認してください。
