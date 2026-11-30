// サンプル6: List・Map・ラムダ式・Stream API
// コレクション操作と Stream を使った宣言的なデータ変換・集計を学びます。
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

public class Sample06CollectionsStreams {

    public static void main(String[] args) {
        System.out.println("=== Sample 06: List・Map・Stream API ===");

        // 1. List と Stream API (filter / map / sum)
        System.out.println("\n[1] List と Stream API");
        List<Integer> numbers = new ArrayList<>(List.of(10, 25, 40, 55, 70, 85));
        numbers.add(100);
        System.out.println("元の数値リスト: " + numbers);

        int threshold = 50;
        List<Integer> doubledLarge = numbers.stream()
                .filter(n -> n >= threshold)
                .map(n -> n * 2)
                .toList();
        int total = doubledLarge.stream()
                .mapToInt(Integer::intValue)
                .sum();

        System.out.println(threshold + " 以上の数を2倍した結果: " + doubledLarge);
        System.out.println("その合計値: " + total);

        // 2. Map を使った単語カウント
        System.out.println("\n[2] Map による単語の出現回数カウント");
        String text = "java is typed and java is fast and fun";
        Map<String, Integer> counts = new HashMap<>();
        for (String word : text.split(" ")) {
            // merge を使うと「未登録なら1、登録済みなら+1」を1行で書けます
            counts.merge(word, 1, Integer::sum);
        }

        List<Map.Entry<String, Integer>> pairs = new ArrayList<>(counts.entrySet());
        pairs.sort((a, b) -> {
            int cmp = Integer.compare(b.getValue(), a.getValue());
            return cmp != 0 ? cmp : a.getKey().compareTo(b.getKey());
        });

        System.out.println("入力文: \"" + text + "\"");
        System.out.println("出現回数ランキング:");
        for (Map.Entry<String, Integer> entry : pairs) {
            System.out.println("  " + entry.getKey() + ": " + entry.getValue() + "回");
        }
    }
}
