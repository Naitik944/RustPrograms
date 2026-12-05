def input_array(n):
    print(f"Enter {n} numbers:")
    return [int(input()) for _ in range(n)]


def process_sum(numbers):
    total = 0
    for number in numbers:
        total += number
    return total


def output_sum(total_sum):
    print(f"\nTotal Sum of numbers is: {total_sum}")


def main():
    n = int(input("Enter the number of elements: "))
    numbers = input_array(n)
    total = process_sum(numbers)
    output_sum(total)


if __name__ == "__main__":
    main()
