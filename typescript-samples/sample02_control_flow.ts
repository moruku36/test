// サンプル2: 条件分岐・三項演算子・ループ（for / while / for...of）・switch
// TypeScriptでの制御構文と、FizzBuzz・成績判定の書き方を学びます。

function fizzbuzz(n: number): string {
  if (n % 15 === 0) {
    return "FizzBuzz";
  }
  if (n % 3 === 0) {
    return "Fizz";
  }
  if (n % 5 === 0) {
    return "Buzz";
  }
  return String(n);
}

function grade(score: number): string {
  // Math.floor(score / 10) で10の位を switch します
  switch (Math.floor(score / 10)) {
    case 10:
    case 9:
      return "A（素晴らしい）";
    case 8:
      return "B（良い）";
    case 7:
      return "C（合格）";
    default:
      return "D（再挑戦）";
  }
}

console.log("=== Sample 02: 条件分岐とループ ===");

// 1. 三項演算子（条件式で値を返す）
console.log("\n[1] 三項演算子");
const score = 85;
const result = score >= 80 ? "合格（優秀）" : "もう少し";
console.log(`点数 ${score}: ${result}`);

// 2. for ループ（1から5までの合計）
console.log("\n[2] for ループ");
let total = 0;
for (let n = 1; n <= 5; n++) {
  total += n;
}
console.log(`1から5までの合計 = ${total}`);

// 3. while ループ
console.log("\n[3] while ループ");
let countdown = 3;
while (countdown > 0) {
  console.log(`カウントダウン: ${countdown}`);
  countdown -= 1;
}
console.log("スタート！");

// 4. for...of と FizzBuzz (1〜15)
console.log("\n[4] for...of と FizzBuzz");
const fbResults: string[] = [];
for (let n = 1; n <= 15; n++) {
  fbResults.push(fizzbuzz(n));
}
console.log(`1〜15: ${fbResults.join(", ")}`);

// 5. switch による成績判定
console.log("\n[5] switch による成績判定");
for (const s of [95, 82, 74, 60]) {
  console.log(`点数 ${s} -> 評価: ${grade(s)}`);
}
