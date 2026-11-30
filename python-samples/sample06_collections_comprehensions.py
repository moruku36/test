# サンプル6: リスト内包表記・ジェネレータ・辞書・Counter
# Pythonらしく簡潔にデータを変換・集計する方法を学びます。

from collections import Counter


def main() -> None:
    print("=== Sample 06: 内包表記・辞書・Counter ===")

    # 1. リスト内包表記とジェネレータ式
    print("\n[1] リスト内包表記と sum(ジェネレータ式)")
    numbers = [10, 25, 40, 55, 70, 85]
    numbers.append(100)
    print(f"元の数値リスト: {numbers}")

    threshold = 50
    doubled_large = [n * 2 for n in numbers if n >= threshold]
    total = sum(n * 2 for n in numbers if n >= threshold)

    print(f"{threshold} 以上の数を2倍した結果: {doubled_large}")
    print(f"その合計値: {total}")

    # 2. dict と Counter による単語カウント
    print("\n[2] 辞書 (dict) と Counter による単語カウント")
    text = "python is clean and python is fun and easy"
    counts: dict[str, int] = {}
    for word in text.split():
        counts[word] = counts.get(word, 0) + 1

    # 回数が多い順 -> 単語の辞書順に並べ替え
    pairs = sorted(counts.items(), key=lambda item: (-item[1], item[0]))

    print(f'入力文: "{text}"')
    print("出現回数ランキング:")
    for word, count in pairs:
        print(f"  {word}: {count}回")

    # 標準ライブラリ collections.Counter を使うとさらに簡単に集計できます
    top_three = Counter(text.split()).most_common(3)
    print(f"Counter.most_common(3): {top_three}")


if __name__ == "__main__":
    main()
