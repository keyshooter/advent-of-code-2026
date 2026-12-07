from .lib import (
    parse_instructions,
    determinate_sum_numbers,
    determinate_max_numbers,
)

def execute():
    with open("microwave.txt", encoding="utf-8") as file:
        text = file.read()

        instructions = parse_instructions(text)

        result = determinate_sum_numbers(instructions)

        print(f"the sum of all the possible values is {result}")

        print(f"{determinate_max_numbers(instructions)}")
