// サンプル1: 変数（const / let）・基本型・タプル・配列・関数と型推論
// TypeScriptの基本的な型注釈と、再代入の可否（const / let）を学びます。

// 2つの数値を足し算する関数
function add(a: number, b: number): number {
  return a + b;
}

// アロー関数を使った書き方
const multiply = (a: number, b: number): number => a * b;

console.log("=== Sample 01: 変数・基本型・関数と型推論 ===");

// 1. const（再代入不可）と let（再代入可）
console.log("\n[1] const と let");
const base = 10;
// base = 20; // コメントを外すとコンパイルエラーになります（constには再代入不可）
console.log(`再代入できない const base = ${base}`);

let count = 0;
console.log(`変更前の count = ${count}`);
count += 1;
console.log(`変更後の count = ${count}`);

// 2. 型推論と明示的な型注釈
console.log("\n[2] 型推論と明示的な型注釈");
const inferred = "型推論された文字列"; // 自動的に string 型と推論される
const explicitCount: number = 42;
console.log(`型推論: ${inferred}`);
console.log(`明示的注釈: ${explicitCount}`);

// 3. 基本的なデータ型・タプル・配列
console.log("\n[3] 基本的なデータ型");
const integer: number = -42;
const decimal: number = 3.14;
const isLearning: boolean = true;
const language: string = "TypeScript";
const user: [string, number] = ["田中", 25]; // タプル（要素数と各位置の型を固定）
const scores: number[] = [80, 90, 100]; // 配列

console.log(`数値 (number, 整数): ${integer}`);
console.log(`数値 (number, 小数): ${decimal}`);
console.log(`真偽値 (boolean): ${isLearning}`);
console.log(`文字列 (string): ${language}`);
console.log(`タプル ([string, number]): 名前=${user[0]}, 年齢=${user[1]}`);
console.log(`配列 (number[]): [${scores.join(", ")}]`);

// 4. 関数とアロー関数
console.log("\n[4] 関数とアロー関数");
console.log(`add(7, 8) = ${add(7, 8)}`);
console.log(`multiply(4, 5) = ${multiply(4, 5)}`);
