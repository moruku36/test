// サンプル3: 値渡しと参照・String不変性 vs StringBuilder・配列コピー
// Javaのプリミティブ値コピーと参照共有、文字列比較（equals）を学びます。
import java.util.Arrays;

public class Sample03ReferencesMutability {

    public static String firstWord(String s) {
        int index = s.indexOf(' ');
        return (index == -1) ? s : s.substring(0, index);
    }

    public static void main(String[] args) {
        System.out.println("=== Sample 03: 参照共有・String不変性・配列コピー ===");

        // 1. プリミティブ型の値コピー
        System.out.println("\n[1] プリミティブ型 (int) の値コピー");
        int a = 10;
        int b = a;
        b += 5;
        System.out.println("a = " + a + ", b = " + b + "（元の a は変わらない）");

        // 2. 配列の参照共有と Arrays.copyOf()
        System.out.println("\n[2] 配列の参照共有と Arrays.copyOf()");
        int[] orig = {1, 2, 3};
        int[] shared = orig;
        int[] copied = Arrays.copyOf(orig, orig.length);
        shared[0] = 99;
        System.out.println("orig (shared経由で変更される): " + Arrays.toString(orig));
        System.out.println("copied (独立したコピー): " + Arrays.toString(copied));

        // 3. String の比較（== ではなく equals を使う）
        System.out.println("\n[3] String の比較 (equals)");
        String s1 = "Java";
        String s2 = new String("Java");
        System.out.println("s1.equals(s2) = " + s1.equals(s2) + "（内容比較には equals を使う）");

        // 4. String（不変）と StringBuilder（可変）
        System.out.println("\n[4] StringBuilder による可変文字列操作");
        StringBuilder sb = new StringBuilder("Java楽しい");
        System.out.println("変更前: \"" + sb + "\"（文字数: " + sb.length() + "文字）");
        sb.append("!");
        System.out.println("変更後: \"" + sb + "\"（文字数: " + sb.length() + "文字）");

        // 5. 部分文字列の切り出し
        System.out.println("\n[5] 文字列の切り出し (substring)");
        String sample1 = "Java 基礎を学ぼう";
        String sample2 = "単一の単語";
        System.out.println("\"" + sample1 + "\" の最初の単語 -> \"" + firstWord(sample1) + "\"");
        System.out.println("\"" + sample2 + "\" の最初の単語 -> \"" + firstWord(sample2) + "\"");
    }
}
