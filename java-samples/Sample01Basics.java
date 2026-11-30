// サンプル1: 変数・final・var・基本型と参照型・メソッド
// Javaの基本的な変数宣言（プリミティブ型 / 参照型 / final / var）とメソッド定義を学びます。
import java.util.Arrays;

public class Sample01Basics {

    public static int add(int a, int b) {
        return a + b;
    }

    public static void main(String[] args) {
        System.out.println("=== Sample 01: 変数・型・メソッド ===");

        // 1. final（再代入不可）と 再代入可能な変数
        System.out.println("\n[1] final と 変数");
        final int base = 10;
        // base = 20; // コメントを外すとコンパイルエラーになります
        int count = 0;
        System.out.println("final int base = " + base + ", 変更前の count = " + count);
        count++;
        System.out.println("変更後の count = " + count);

        // 2. var による型推論（Java 10+、ローカル変数のみ）
        System.out.println("\n[2] var による型推論");
        var inferred = "var で型推論された文字列";
        System.out.println(inferred);

        // 3. プリミティブ型と参照型
        System.out.println("\n[3] 基本的なデータ型");
        int integer = -42;
        double decimal = 3.14;
        boolean isLearning = true;
        String language = "Java";
        int[] scores = {80, 90, 100};

        System.out.println("整数 (int): " + integer);
        System.out.println("小数 (double): " + decimal);
        System.out.println("真偽値 (boolean): " + isLearning);
        System.out.println("文字列 (String): " + language);
        System.out.println("配列 (int[]): " + Arrays.toString(scores));

        // 4. メソッドの呼び出し
        System.out.println("\n[4] メソッドの呼び出し");
        System.out.println("add(7, 8) = " + add(7, 8));
    }
}
