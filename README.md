# test

[English](README.md) | [日本語](README.ja.md)

A test environment (sandbox) for trying out code, tools and workflows. It is not a product or a library: files may be changed, broken or removed at any time.

The repository is public, so do not commit credentials, personal data or anything else that should stay private.

## Contents

| File | What it is | State |
| --- | --- | --- |
| [test.go](test.go) | Go exercises 1–6 | Already implemented, although the exercise comments remain |
| [Test.java](Test.java) | Java exercises 1–8 | Unsolved: methods return placeholder values |
| [AnswerJava.java](AnswerJava.java) | Solutions to the Java exercises | Implemented |
| [AnswerJava.class](AnswerJava.class), [AnswerJava$Student.class](AnswerJava$Student.class) | Compiled Java output | Build artifacts kept in the repository |
| [test.js](test.js) | A function returning the number of days between two dates | Defines the function only, so running it prints nothing |
| [test.py](test.py) | A Two Sum solution | `List` is not imported, which raises `NameError` on Python 3.13 and earlier |
| [azuredeploy.json](azuredeploy.json) | Azure Resource Manager template | Empty: it declares no resources |
| [rust-samples/](rust-samples/README.md) | Rust study samples 1–6 and explanations | Implemented, with [Cargo.toml](rust-samples/Cargo.toml) and a Japanese study guide |

The exercise comments and program output are in Japanese.

## Running the files

Go:

```bash
go run test.go
```

Java (JDK). `-d out` keeps new class files away from the committed ones:

```bash
javac -encoding UTF-8 -d out Test.java
java -cp out Test
```

```bash
javac -encoding UTF-8 -d out AnswerJava.java
java -cp out AnswerJava
```

Rust (Cargo or standalone `rustc`; see [rust-samples/README.md](rust-samples/README.md) for details):

```bash
cd rust-samples
cargo run --bin sample01_basics
cargo check --bins
```

```bash
cd rust-samples
rustc --edition 2021 sample01_basics.rs
./sample01_basics # .\sample01_basics.exe on Windows PowerShell
```

There is no automated test suite or CI. Check results by comparing each program's output with the expected values it prints.
