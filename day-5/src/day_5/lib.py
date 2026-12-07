
OCT = "oct"
BKSP = "bksp"
TRANS = "->"
DIV = "/"
MUL = "*"

def parse_instructions(raw_instructions: str) -> list[str]:
    return raw_instructions.split(" ")


def is_operation(instruction: str):
    return (OCT in instruction or BKSP in instruction or TRANS in instruction or DIV in instruction or MUL in instruction)


def apply_instruction(number_at_point: str, instruction: str) -> tuple[int, str]:
    number_to_break = number_at_point[:]

    if OCT in instruction:
        num = int(number_to_break)
        num_oct = int(oct(num)[2:])
        number_to_break = str(num_oct)
        return num_oct, number_to_break
    elif BKSP in instruction:
        number_to_break = number_to_break[:-1]
        if number_to_break != "":
            return int(number_to_break), number_to_break
        return 0, "0"
    elif TRANS in instruction:
        number_to_break = number_to_break.replace(instruction[1], instruction[4])
        return int(number_to_break), number_to_break
    elif DIV in instruction:
        num = int(number_to_break) // int(instruction[2])
        return num, str(num)
    elif MUL in instruction:
        num = int(number_to_break) * int(instruction[2])
        return num, f"{num}"
    number_to_break = f"{number_to_break}{instruction[1]}"
    return int(number_to_break), number_to_break


def determinate_sum_numbers(instruction_set: list[str]) -> int:
    result: set[int] = {0}
    number_at_start = "0"

    for instruction_1 in instruction_set:
        number_at_instruction_1 = number_at_start[:]

        num_result, number_at_instruction_1 = apply_instruction(number_at_instruction_1, instruction_1)
        result.add(num_result)

        for instruction_2 in instruction_set:
            number_at_instruction_2 = number_at_instruction_1[:]

            num_result, number_at_instruction_2 = apply_instruction(number_at_instruction_2, instruction_2)
            result.add(num_result)

            for instruction_3 in instruction_set:
                if number_at_instruction_2 == "":
                    break
                number_at_instruction_3 = number_at_instruction_2[:]

                num_result, number_at_instruction_3 = apply_instruction(number_at_instruction_3, instruction_3)
                result.add(num_result)

    return sum(result)


def determinate_max_numbers(instruction_set: list[str]) -> int:
    result: set[int] = {0}
    instructions_length = len(instruction_set)

    is_result_growing = True

    while is_result_growing:
        current_result_state = set(list(result)[:])

        for num in current_result_state:
            for instruction in instruction_set:
                number_permutation = str(num)
                num_result, number_permutation = apply_instruction(number_permutation, instruction)

                if len(number_permutation) < 5:
                    result.add(num_result)
        is_result_growing = len(current_result_state) != len(result)


    return sum(result)
