# サンプル1: 変数・型ヒント・基本型・関数・f-string
# Pythonの基本的な変数、型ヒント（Type Hints）、関数定義を学びます。


def add(a: int, b: int) -> int:
    """2つの整数を足し算して返す。"""
    return a + b


def greet(name: str, greeting: str = "こんにちは") -> str:
    """デフォルト引数を使った挨拶文を返す。"""
    return f"{greeting}、{name}さん！"


def main() -> None:
    print("=== Sample 01: 変数・型ヒント・基本型・関数 ===")

    # 1. 変数と動的型付け（再代入可能）
    print("\n[1] 変数と再代入")
    x: int = 10
    print(f"最初の x = {x}")

    count: int = 0
    print(f"変更前の count = {count}")
    count += 1
    print(f"変更後の count = {count}")

    # 2. 基本的なデータ型（型ヒント付き）
    print("\n[2] 基本的なデータ型")
    integer: int = -42
    decimal: float = 3.14
    is_learning: bool = True
    language: str = "Python"
    user: tuple[str, int] = ("田中", 25)
    scores: list[int] = [80, 90, 100]

    print(f"整数 (int): {integer}")
    print(f"小数 (float): {decimal}")
    print(f"真偽値 (bool): {is_learning}")
    print(f"文字列 (str): {language}")
    print(f"タプル (tuple[str, int]): 名前={user[0]}, 年齢={user[1]}")
    print(f"リスト (list[int]): {scores}")

    # 3. 関数とデフォルト引数
    print("\n[3] 関数とデフォルト引数")
    print(f"add(7, 8) = {add(7, 8)}")
    print(greet("佐藤"))
    print(greet("鈴木", greeting="こんばんは"))


if __name__ == "__main__":
    main()
