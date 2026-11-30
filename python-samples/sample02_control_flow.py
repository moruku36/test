# サンプル2: 条件分岐・ループ・match文（Python 3.10+）
# 条件式、for / while ループ、構造的パターンマッチング（match）を学びます。


def fizzbuzz(n: int) -> str:
    """タプルに対する match 文を使った FizzBuzz。"""
    match (n % 3, n % 5):
        case (0, 0):
            return "FizzBuzz"
        case (0, _):
            return "Fizz"
        case (_, 0):
            return "Buzz"
        case _:
            return str(n)


def grade(score: int) -> str:
    """ガード条件（if）付きの match 文で成績を判定する。"""
    match score:
        case s if s >= 90:
            return "A（素晴らしい）"
        case s if s >= 80:
            return "B（良い）"
        case s if s >= 70:
            return "C（合格）"
        case _:
            return "D（再挑戦）"


def main() -> None:
    print("=== Sample 02: 条件分岐とループ ===")

    # 1. 条件式（三項演算子に相当）
    print("\n[1] 条件式")
    score = 85
    result = "合格（優秀）" if score >= 80 else "もう少し"
    print(f"点数 {score}: {result}")

    # 2. for ループ（range(1, 6) は 1〜5 を生成）
    print("\n[2] for ループ")
    total = 0
    for n in range(1, 6):
        total += n
    print(f"1から5までの合計 = {total}")

    # 3. while ループ
    print("\n[3] while ループ")
    countdown = 3
    while countdown > 0:
        print(f"カウントダウン: {countdown}")
        countdown -= 1
    print("スタート！")

    # 4. break を使ったループの早期終了
    print("\n[4] break によるループ終了")
    doubled = 0
    for counter in range(1, 100):
        if counter == 5:
            doubled = counter * 2
            break
    print(f"counter == 5 で break した値 (counter * 2) = {doubled}")

    # 5. match による FizzBuzz (1〜15)
    print("\n[5] match による FizzBuzz")
    fb_results = [fizzbuzz(n) for n in range(1, 16)]
    print(f"1〜15: {', '.join(fb_results)}")

    # 6. match のガード条件で成績判定
    print("\n[6] match のガード条件で成績判定")
    for s in [95, 82, 74, 60]:
        print(f"点数 {s} -> 評価: {grade(s)}")


if __name__ == "__main__":
    main()
