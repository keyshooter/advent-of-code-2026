import pytest
from day_5.lib import parse_instructions, determinate_sum_numbers

instruction_set = "[9] [*9] [/2] [1->9] [oct] [bksp]"


def test_part1():
    expected = 4268

    parsed_instructions = parse_instructions(instruction_set)

    result = determinate_sum_numbers(parsed_instructions)

    assert expected == result
