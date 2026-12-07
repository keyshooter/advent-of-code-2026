import pytest
from day_5.lib import parse_instructions, determinate_max_numbers

instruction_set = "[9] [*9] [/2] [1->9] [oct] [bksp]"


def test_part2():
    expected = 35332647

    parsed_instructions = parse_instructions(instruction_set)

    result = determinate_max_numbers(parsed_instructions)

    assert expected == result
