def main() -> None:
    try:
        number_of_packs: int = int(input("Number of packs: "))
        points: list[int] = [
            int(point) for point in input("Enter space separated points: ").split()
        ]
        target: int = int(input("Enter target: "))
        pairs: int = 0
        if not number_of_packs or len(points) != number_of_packs:
            print("Invalid Input")
            return

        for i in range(len(points)):
            for j in range((i + 2), len(points)):
                if (points[i] + points[j]) == target:
                    pairs += 1

        print(f"Pairs: {pairs}")

    except (ValueError, EOFError):
        print("Failed")
        return


if __name__ == "__main__":
    main()
