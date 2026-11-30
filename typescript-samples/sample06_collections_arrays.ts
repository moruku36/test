// サンプル6: 配列メソッドチェーン・Map・ジェネリクス
// 高階関数（filter / map / reduce）と Map、型安全なジェネリクスを学びます。

// ジェネリック関数: 配列の型 T を保ったまま先頭要素またはフォールバックを返す
function firstOrDefault<T>(items: readonly T[], fallback: T): T {
  return items.length > 0 ? items[0] : fallback;
}

console.log("=== Sample 06: 配列メソッド・Map・ジェネリクス ===");

// 1. 配列とメソッドチェーン (filter / map / reduce)
console.log("\n[1] 配列の filter / map / reduce");
const numbers = [10, 25, 40, 55, 70, 85];
numbers.push(100);
console.log(`元の数値リスト: [${numbers.join(", ")}]`);

const threshold = 50;
const doubledLarge = numbers
  .filter((n) => n >= threshold)
  .map((n) => n * 2);
const total = doubledLarge.reduce((acc, n) => acc + n, 0);

console.log(`${threshold} 以上の数を2倍した結果: [${doubledLarge.join(", ")}]`);
console.log(`その合計値: ${total}`);
console.log(`firstOrDefault(doubledLarge, -1) = ${firstOrDefault(doubledLarge, -1)}`);
console.log(`firstOrDefault([], -1) = ${firstOrDefault<number>([], -1)}`);

// 2. Map を使った単語カウント
console.log("\n[2] Map による単語の出現回数カウント");
const text = "ts is typed and ts is safe and fun";
const counts = new Map<string, number>();

for (const word of text.split(" ")) {
  counts.set(word, (counts.get(word) ?? 0) + 1);
}

const pairs = [...counts.entries()].sort(
  (a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
);

console.log(`入力文: "${text}"`);
console.log("出現回数ランキング:");
for (const [word, count] of pairs) {
  console.log(`  ${word}: ${count}回`);
}
