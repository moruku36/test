# test

[English](README.md) | [日本語](README.ja.md)

コードやツール、作業手順を試すためのテスト環境（サンドボックス）です。製品やライブラリではないため、ファイルは予告なく変更したり、壊れたり、削除されたりすることがあります。

このリポジトリは公開されています。認証情報や個人情報など、公開してはいけないものはコミットしないでください。

## ファイル一覧

| ファイル | 内容 | 状態 |
| --- | --- | --- |
| [test.go](test.go) | Goの練習問題1〜6 | 問題文のコメントは残っていますが、実装済みです |
| [Test.java](Test.java) | Javaの練習問題1〜8 | 未解答です。各メソッドは仮の値を返します |
| [AnswerJava.java](AnswerJava.java) | Java練習問題の解答例 | 実装済みです |
| [AnswerJava.class](AnswerJava.class)、[AnswerJava$Student.class](AnswerJava$Student.class) | Javaのコンパイル結果 | ビルド生成物がリポジトリに含まれています |
| [test.js](test.js) | 2つの日付の間の日数を返す関数 | 関数の定義のみで、実行しても何も出力しません |
| [test.py](test.py) | Two Sumの解答 | `List` がインポートされていないため、Python 3.13以前では `NameError` になります |
| [azuredeploy.json](azuredeploy.json) | Azure Resource Managerテンプレート | 空のテンプレートで、リソースは定義していません |
| [rust-samples/](rust-samples/README.md) | Rustの学習用サンプルコード1〜6と解説 | 実装済みです。[Cargo.toml](rust-samples/Cargo.toml) と詳しい解説を含みます |

練習問題のコメントとプログラムの出力は日本語です。

## 実行方法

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

Rust（Cargo または単体の `rustc` が必要です。詳細は [rust-samples/README.md](rust-samples/README.md) を参照してください）:

```bash
cd rust-samples
cargo run --bin sample01_basics
cargo check --bins
```

```bash
cd rust-samples
rustc --edition 2021 sample01_basics.rs
./sample01_basics # Windows PowerShell では .\sample01_basics.exe
```

自動テストやCIはありません。各プログラムが出力する期待値と実際の結果を見比べて確認してください。
