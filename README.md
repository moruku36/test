# test

[English](README.md) | [日本語](README.ja.md)

A test environment (sandbox) for trying out code, tools and workflows. It is not a product or a library: files may be changed, broken or removed at any time.

The repository is public, so do not commit credentials, personal data or anything else that should stay private.

## Contents

Language study sample collections (each directory includes a Japanese `README.md` with explanations and expected output):

| Directory | What it is | State |
| --- | --- | --- |
| [rust-samples/](rust-samples/README.md) | Rust study samples 1–6 and explanations | Implemented, with [Cargo.toml](rust-samples/Cargo.toml) and a Japanese study guide |
| [python-samples/](python-samples/README.md) | Python study samples 1–6 and explanations | Implemented (Python 3.10+, standard library only) |
| [typescript-samples/](typescript-samples/README.md) | TypeScript study samples 1–6 and explanations | Implemented, with [package.json](typescript-samples/package.json) and [tsconfig.json](typescript-samples/tsconfig.json) |
| [go-samples/](go-samples/README.md) | Go study samples 1–6 and explanations | Implemented, with [go.mod](go-samples/go.mod) and per-sample packages |
| [java-samples/](java-samples/README.md) | Java study samples 1–6 and explanations | Implemented (Java 17+, standard library only) |

### Other standalone files

| File | What it is | State |
| --- | --- | --- |
| [test.go](test.go) | Go exercises 1–6 | Already implemented, although the exercise comments remain |
| [Test.java](Test.java) | Java exercises 1–8 | Unsolved: methods return placeholder values |
| [AnswerJava.java](AnswerJava.java) | Solutions to the Java exercises | Implemented |
| [AnswerJava.class](AnswerJava.class), [AnswerJava$Student.class](AnswerJava$Student.class) | Compiled Java output | Build artifacts kept in the repository |
| [test.js](test.js) | A function returning the number of days between two dates | Defines the function only, so running it prints nothing |
| [test.py](test.py) | A Two Sum solution | `List` is not imported, which raises `NameError` on Python 3.13 and earlier |
| [azuredeploy.json](azuredeploy.json) | Azure Resource Manager template | Empty: it declares no resources |

Comments and program output are in Japanese.

## Running the files

### Language study samples (`*-samples/`)

Rust (see [rust-samples/README.md](rust-samples/README.md) for details):

```bash
cd rust-samples
cargo run --bin sample01_basics
```

Python (Python 3.10+; see [python-samples/README.md](python-samples/README.md) for details):

```bash
cd python-samples
python3 sample01_basics.py   # py sample01_basics.py on Windows
```

TypeScript (Node.js v22.18+ / v24+ / v26+ or `tsx`; see [typescript-samples/README.md](typescript-samples/README.md) for details):

```bash
cd typescript-samples
node sample01_basics.ts
```

Go (Go 1.21+; see [go-samples/README.md](go-samples/README.md) for details):

```bash
cd go-samples
go run ./sample01_basics
```

Java (JDK 17+; see [java-samples/README.md](java-samples/README.md) for details):

```bash
cd java-samples
java Sample01Basics.java
```

### Standalone root files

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

There is no automated test suite or CI. Check results by comparing each program's output with the expected values (see each directory's `README.md` or the expected output printed by each standalone file).
