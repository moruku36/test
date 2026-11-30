// サンプル5: Optional<T> と 例外処理（try / catch / finally）
// null チェックの代わりに Optional を使う方法と、標準的な例外処理を学びます。
import java.util.Optional;

public class Sample05ErrorHandling {

    public static Optional<Integer> findIndex(int[] numbers, int target) {
        for (int i = 0; i < numbers.length; i++) {
            if (numbers[i] == target) {
                return Optional.of(i);
            }
        }
        return Optional.empty();
    }

    public static Optional<Integer> getAt(int[] numbers, int index) {
        if (index >= 0 && index < numbers.length) {
            return Optional.of(numbers[index]);
        }
        return Optional.empty();
    }

    public static double divide(double a, double b) {
        if (b == 0) {
            throw new ArithmeticException("0で割ることはできません");
        }
        return a / b;
    }

    public static double parseNumber(String text) {
        try {
            return Double.parseDouble(text);
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException("'" + text + "' は数値に変換できません", e);
        }
    }

    public static double parseAndDivide(String aText, String bText) {
        double a = parseNumber(aText);
        double b = parseNumber(bText);
        return divide(a, b);
    }

    public static void main(String[] args) {
        System.out.println("=== Sample 05: エラーハンドリング (Optional / 例外) ===");

        // 1. Optional<T> の扱い方
        System.out.println("\n[1] Optional<T>（値があるかもしれない）");
        int[] nums = {10, 20, 30, 40};

        findIndex(nums, 30).ifPresentOrElse(
                idx -> System.out.println("30 はインデックス " + idx + " にあります"),
                () -> System.out.println("30 は見つかりませんでした")
        );

        findIndex(nums, 99).ifPresentOrElse(
                idx -> System.out.println("99 はインデックス " + idx + " にあります"),
                () -> System.out.println("99 は見つかりませんでした")
        );

        int outOfBounds = getAt(nums, 10).orElse(0);
        System.out.println("範囲外 getAt(nums, 10) のデフォルト値 = " + outOfBounds);

        // 2. try / catch / finally による例外処理
        System.out.println("\n[2] try / catch / finally による例外処理");
        String[][] cases = {{"10", "4"}, {"10", "0"}, {"abc", "2"}};
        for (String[] pair : cases) {
            try {
                double value = parseAndDivide(pair[0], pair[1]);
                System.out.println(pair[0] + " ÷ " + pair[1] + " = " + value);
            } catch (IllegalArgumentException | ArithmeticException e) {
                System.out.println(pair[0] + " ÷ " + pair[1] + " -> エラー: " + e.getMessage());
            } finally {
                System.out.println("  (" + pair[0] + ", " + pair[1] + ") のチェック完了");
            }
        }
    }
}
