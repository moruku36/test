# サンプル3: イミュータブル／ミュータブル・参照共有・コピー・スライス
# Pythonの変数が「オブジェクトへの参照」であることを理解します。

import copy


def first_word(s: str) -> str:
    """最初の半角スペースより前の部分文字列を返す。"""
    index = s.find(" ")
    return s if index == -1 else s[:index]


def append_item(item: str, items: list[str] | None = None) -> list[str]:
    """ミュータブルなデフォルト引数（items=[]）を避ける安全な書き方。"""
    if items is None:
        items = []
    items.append(item)
    return items


def main() -> None:
    print("=== Sample 03: 参照共有・コピー・スライス ===")

    # 1. イミュータブル型（int）の再代入
    print("\n[1] イミュータブル型 (int)")
    a = 10
    b = a
    b += 5
    print(f"a = {a}, b = {b}（元の a は変わらない）")

    # 2. ミュータブル型（list）の参照共有と浅いコピー
    print("\n[2] ミュータブル型 (list) の参照共有と .copy()")
    orig = [1, 2, 3]
    alias = orig  # 同じリストを指す
    copied = orig.copy()  # 新しいリストを作る（浅いコピー）
    alias.append(4)
    print(f"orig (alias経由で変更される): {orig}")
    print(f"copied (影響を受けない): {copied}")

    # 3. 浅いコピー vs 深いコピー（ネストしたリスト）
    print("\n[3] 浅いコピー vs copy.deepcopy()")
    nested = [[1, 2], [3, 4]]
    shallow = nested.copy()
    deep = copy.deepcopy(nested)
    nested[0].append(99)
    print(f"shallow (内側のリストは共有される): {shallow}")
    print(f"deep (内側まで完全に独立): {deep}")

    # 4. 文字列の長さとスライス
    print("\n[4] 文字列（イミュータブル）とスライス")
    message = "Python楽しい"
    excited = message + "!"
    print(f'変更前: "{message}"（文字数: {len(message)}文字）')
    print(f'変更後: "{excited}"（文字数: {len(excited)}文字）')

    nums = [10, 20, 30, 40, 50]
    print(f"nums[1:4] = {nums[1:4]}")
    print(f"nums[::-1] = {nums[::-1]}")

    sample1 = "Python 基礎を学ぼう"
    sample2 = "単一の単語"
    print(f'"{sample1}" の最初の単語 -> "{first_word(sample1)}"')
    print(f'"{sample2}" の最初の単語 -> "{first_word(sample2)}"')

    # 5. デフォルト引数の安全な扱い
    print("\n[5] ミュータブルデフォルト引数を避ける")
    print(f'1回目: {append_item("apple")}')
    print(f'2回目: {append_item("banana")}')


if __name__ == "__main__":
    main()
