# サンプル5: None（T | None）と例外処理（try / except / else / finally）
# Pythonでの「値がない」表現と例外ハンドリングの基本を学びます。


def find_index(numbers: list[int], target: int) -> int | None:
    """要素が見つかればインデックス、見つからなければ None を返す。"""
    for index, num in enumerate(numbers):
        if num == target:
            return index
    return None


def divide(a: float, b: float) -> float:
    """0で割ろうとした場合に ZeroDivisionError を送出する。"""
    if b == 0:
        raise ZeroDivisionError("0で割ることはできません")
    return a / b


def parse_number(text: str) -> float:
    """文字列を float に変換する。変換できない場合は分かりやすいメッセージで送出する。"""
    try:
        return float(text)
    except ValueError as exc:
        raise ValueError(f"'{text}' は数値に変換できません") from exc


def parse_and_divide(a_text: str, b_text: str) -> float:
    a = parse_number(a_text)
    b = parse_number(b_text)
    return divide(a, b)


def main() -> None:
    print("=== Sample 05: エラーハンドリング (None / 例外) ===")

    # 1. None の扱い方
    print("\n[1] int | None（値があるかもしれない）")
    nums = [10, 20, 30, 40]

    idx30 = find_index(nums, 30)
    if idx30 is not None:
        print(f"30 はインデックス {idx30} にあります")
    else:
        print("30 は見つかりませんでした")

    idx99 = find_index(nums, 99)
    if idx99 is not None:
        print(f"99 はインデックス {idx99} にあります")
    else:
        print("99 は見つかりませんでした")

    out_of_bounds = nums[10] if 10 < len(nums) else 0
    print(f"範囲外 nums[10] のデフォルト値 = {out_of_bounds}")

    # 2. try / except / else / finally
    print("\n[2] try / except / else / finally による例外処理")
    for a_text, b_text in [("10", "4"), ("10", "0"), ("abc", "2")]:
        try:
            value = parse_and_divide(a_text, b_text)
        except (ValueError, ZeroDivisionError) as err:
            print(f"{a_text} ÷ {b_text} -> エラー: {err}")
        else:
            print(f"{a_text} ÷ {b_text} = {value}")
        finally:
            print(f"  ({a_text}, {b_text}) のチェック完了")


if __name__ == "__main__":
    main()
