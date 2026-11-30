// サンプル4: クラス・record・interface・ポリモーフィズム（Java 17+）
// クラスによるカプセル化、record による不変データ定義、interface を学びます。

public class Sample04ClassesInterfaces {

    interface Describe {
        String describe();
    }

    static class Student implements Describe {
        private final String name;
        private final int[] scores;

        public Student(String name, int[] scores) {
            this.name = name;
            this.scores = scores;
        }

        public double average() {
            if (scores.length == 0) {
                return 0.0;
            }
            int sum = 0;
            for (int score : scores) {
                sum += score;
            }
            return (double) sum / scores.length;
        }

        @Override
        public String describe() {
            return String.format("学生: %s（受験数: %d回, 平均点: %.1f点）",
                    name, scores.length, average());
        }
    }

    interface Shape extends Describe {
        double area();
    }

    // Java 16+ の record: フィールド・コンストラクタ・getter・equals/hashCode を簡潔に定義
    record Circle(double radius) implements Shape {
        @Override
        public double area() {
            return Math.PI * radius * radius;
        }

        @Override
        public String describe() {
            return String.format("図形: 円（半径 %.1f）-> 面積: %.2f", radius, area());
        }
    }

    record Rectangle(double width, double height) implements Shape {
        @Override
        public double area() {
            return width * height;
        }

        @Override
        public String describe() {
            return String.format("図形: 長方形（幅 %.1f, 高さ %.1f）-> 面積: %.2f",
                    width, height, area());
        }
    }

    public static void printDescription(Describe item) {
        System.out.println(item.describe());
    }

    public static void main(String[] args) {
        System.out.println("=== Sample 04: クラス・record・interface ===");
        System.out.println();

        Student student = new Student("田中太郎", new int[]{85, 92, 78, 96, 88});
        Shape circle = new Circle(3.0);
        Shape rect = new Rectangle(4.0, 5.0);

        printDescription(student);
        printDescription(circle);
        printDescription(rect);
    }
}
