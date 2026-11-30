// サンプル4: interface・クラス・判別共用体（Discriminated Union）と never 網羅性チェック
// TypeScriptならではの「判別共用体 + switch + never」の安全な設計を学びます。

interface Describe {
  describe(): string;
}

class Student implements Describe {
  private readonly name: string;
  private readonly scores: readonly number[];

  constructor(name: string, scores: readonly number[]) {
    this.name = name;
    this.scores = scores;
  }

  average(): number {
    if (this.scores.length === 0) {
      return 0;
    }
    const sum = this.scores.reduce((acc, s) => acc + s, 0);
    return sum / this.scores.length;
  }

  describe(): string {
    return `学生: ${this.name}（受験数: ${this.scores.length}回, 平均点: ${this.average().toFixed(1)}点）`;
  }
}

// 判別共用体（kind プロパティでバリアントを見分ける）
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rectangle"; width: number; height: number };

function area(shape: Shape): number {
  switch (shape.kind) {
    case "circle":
      return Math.PI * shape.radius * shape.radius;
    case "rectangle":
      return shape.width * shape.height;
    default: {
      // Shape に新しい種類を足して case を書き忘れると、ここでコンパイルエラーになります
      const exhaustiveCheck: never = shape;
      return exhaustiveCheck;
    }
  }
}

function describeShape(shape: Shape): Describe {
  return {
    describe(): string {
      const a = area(shape).toFixed(2);
      switch (shape.kind) {
        case "circle":
          return `図形: 円（半径 ${shape.radius.toFixed(1)}）-> 面積: ${a}`;
        case "rectangle":
          return `図形: 長方形（幅 ${shape.width.toFixed(1)}, 高さ ${shape.height.toFixed(1)}）-> 面積: ${a}`;
      }
    },
  };
}

function printDescription(item: Describe): void {
  console.log(item.describe());
}

console.log("=== Sample 04: interface・クラス・判別共用体 ===");
console.log();

const student = new Student("田中太郎", [85, 92, 78, 96, 88]);
const circle: Shape = { kind: "circle", radius: 3.0 };
const rect: Shape = { kind: "rectangle", width: 4.0, height: 5.0 };

printDescription(student);
printDescription(describeShape(circle));
printDescription(describeShape(rect));
