// サンプル5: undefined・?. / ??・Result型と try/catch
// 値がない可能性とエラーを安全に扱うパターンを学びます。

function findIndex(numbers: readonly number[], target: number): number | undefined {
  for (let i = 0; i < numbers.length; i++) {
    if (numbers[i] === target) {
      return i;
    }
  }
  return undefined;
}

type Result<T, E> =
  | { ok: true; value: T }
  | { ok: false; error: E };

function divide(a: number, b: number): Result<number, string> {
  if (b === 0) {
    return { ok: false, error: "0で割ることはできません" };
  }
  return { ok: true, value: a / b };
}

function parseNumber(text: string): Result<number, string> {
  const trimmed = text.trim();
  const parsed = Number(trimmed);
  if (trimmed === "" || !Number.isFinite(parsed)) {
    return { ok: false, error: `'${text}' は数値に変換できません` };
  }
  return { ok: true, value: parsed };
}

function parseAndDivide(aText: string, bText: string): Result<number, string> {
  const aResult = parseNumber(aText);
  if (!aResult.ok) {
    return aResult;
  }
  const bResult = parseNumber(bText);
  if (!bResult.ok) {
    return bResult;
  }
  return divide(aResult.value, bResult.value);
}

console.log("=== Sample 05: エラーハンドリング (undefined / Result / try-catch) ===");

// 1. undefined, Optional Chaining (?.), Nullish Coalescing (??)
console.log("\n[1] undefined と ?. / ??");
const nums = [10, 20, 30, 40];

const idx30 = findIndex(nums, 30);
if (idx30 !== undefined) {
  console.log(`30 はインデックス ${idx30} にあります`);
} else {
  console.log("30 は見つかりませんでした");
}

const idx99 = findIndex(nums, 99);
if (idx99 !== undefined) {
  console.log(`99 はインデックス ${idx99} にあります`);
} else {
  console.log("99 は見つかりませんでした");
}

// 範囲外アクセスのデフォルト値（?? は null と undefined のときだけ右辺を使う）
const outOfBounds = nums.at(10) ?? 0;
console.log(`範囲外 nums.at(10) のデフォルト値 = ${outOfBounds}`);

// Optional Chaining (?.) でネストした省略可能プロパティを安全に読む
const profile: { user?: { nickname?: string } } = {};
const nickname = profile.user?.nickname ?? "ゲスト";
console.log(`ニックネーム = ${nickname}`);

// 2. Result 型を使ったエラー処理
console.log("\n[2] Result<T, E> 型によるエラーハンドリング");
for (const [aText, bText] of [
  ["10", "4"],
  ["10", "0"],
  ["abc", "2"],
] as const) {
  const res = parseAndDivide(aText, bText);
  if (res.ok) {
    console.log(`${aText} ÷ ${bText} = ${res.value}`);
  } else {
    console.log(`${aText} ÷ ${bText} -> エラー: ${res.error}`);
  }
}

// 3. try / catch (JSON.parse の例外処理)
console.log("\n[3] try / catch と unknown 型エラーの絞り込み");
try {
  JSON.parse("{broken}");
} catch (err: unknown) {
  const message = err instanceof Error ? err.message : String(err);
  console.log(`JSON 解析エラーを捕捉しました: ${message.split("\n")[0]}`);
}
