// サンプル3: readonly・参照の共有とスプレッドコピー・ユニオン型と型の絞り込み
// TypeScriptの不変性指定と「型の絞り込み（Type Narrowing）」を学びます。

// readonly を付けると、関数内で配列が誤って書き換えられるのをコンパイル時に防げます
function sumReadonly(items: readonly number[]): number {
  let total = 0;
  for (const item of items) {
    total += item;
  }
  return total;
}

// 文字列に "!" を付けて返す（JS/TSの文字列自体はイミュータブル）
function appendExclamation(s: string): string {
  return `${s}!`;
}

// 最初の空白より前を取り出す
function firstWord(s: string): string {
  const index = s.indexOf(" ");
  return index === -1 ? s : s.slice(0, index);
}

// ユニオン型（string | number）を typeof で絞り込む（Type Narrowing）
function formatValue(value: string | number): string {
  if (typeof value === "string") {
    // ここでは value は string 型に絞り込まれています
    return `文字列 "${value}" (${value.length}文字)`;
  }
  // ここでは自動的に number 型になります
  return `数値 ${value.toFixed(1)}`;
}

console.log("=== Sample 03: readonly・コピー・型の絞り込み ===");

// 1. 参照の共有とスプレッド構文によるコピー
console.log("\n[1] 配列の参照共有とスプレッドコピー ([...arr])");
const original = [1, 2, 3];
const sharedRef = original; // 同じ配列を参照する
const cloned = [...original]; // 新しい配列として浅いコピーを作る
sharedRef.push(4);
console.log(`original (sharedRef経由で変更される): [${original.join(", ")}]`);
console.log(`cloned (独立したコピー): [${cloned.join(", ")}]`);

// 2. readonly と as const
console.log("\n[2] readonly 配列と as const");
const fixedNumbers = [10, 20, 30] as const;
// fixedNumbers.push(40); // コメントを外すとコンパイルエラーになります
console.log(`fixedNumbers の合計 = ${sumReadonly(fixedNumbers)}`);

// 3. 文字列操作とスライス
console.log("\n[3] 文字列の長さとスライス");
const message = "TS楽しい";
const excited = appendExclamation(message);
console.log(`変更前: "${message}"（文字数: ${message.length}文字）`);
console.log(`変更後: "${excited}"（文字数: ${excited.length}文字）`);

const sample1 = "TS 型安全を学ぼう";
const sample2 = "単一の単語";
console.log(`"${sample1}" の最初の単語 -> "${firstWord(sample1)}"`);
console.log(`"${sample2}" の最初の単語 -> "${firstWord(sample2)}"`);

// 4. ユニオン型と型の絞り込み
console.log("\n[4] ユニオン型と typeof による型の絞り込み");
console.log(formatValue("hello"));
console.log(formatValue(12.34));
