// サンプル2: if / 三項演算子・for / 拡張for・while・switch式（Java 17+）
// Javaの制御構文と、値を直接返せる switch 式（-> 記法）を学びます。
import java.util.ArrayList;
import java.util.List;

public class Sample02ControlFlow {

    public static String fizzBuzz(int n) {
        if (n % 15 == 0) {
            return "FizzBuzz";
        }
        if (n % 3 == 0) {
            return "Fizz";
        }
        if (n % 5 == 0) {
            return "Buzz";
        }
        return String.valueOf(n);
    }

    public static String grade(int score) {
        // Java 14+ の switch 式（break 不要で値をそのまま返せます）
        return switch (score / 10) {
            case 10, 9 -> "A（素晴らしい）";
            case 8 -> "B（良い）";
            case 7 -> "C（合格）";
            default -> "D（再挑戦）";
        };
    }

    public static void main(String[] args) {
        System.out.println("=== Sample 02: 条件分岐とループ ===");

        // 1. 三項演算子
        System.out.println("\n[1] 三項演算子");
        int score = 85;
        String result = (score >= 80) ? "合格（優秀）" : "もう少し";
        System.out.println("点数 " + score + ": " + result);

        // 2. for ループ（1から5までの合計）
        System.out.println("\n[2] for ループ");
        int total = 0;
        for (int i = 1; i <= 5; i++) {
            total += i;
        }
        System.out.println("1から5までの合計 = " + total);

        // 3. while ループ
        System.out.println("\n[3] while ループ");
        int countdown = 3;
        while (countdown > 0) {
            System.out.println("カウントダウン: " + countdown);
            countdown--;
        }
        System.out.println("スタート！");

        // 4. FizzBuzz (1〜15)
        System.out.println("\n[4] FizzBuzz (1〜15)");
        List<String> fbResults = new ArrayList<>();
        for (int n = 1; n <= 15; n++) {
            fbResults.add(fizzBuzz(n));
        }
        System.out.println("1〜15: " + String.join(", ", fbResults));

        // 5. 拡張 for 文と switch 式による成績判定
        System.out.println("\n[5] switch 式による成績判定");
        for (int s : new int[]{95, 82, 74, 60}) {
            System.out.println("点数 " + s + " -> 評価: " + grade(s));
        }
    }
}
