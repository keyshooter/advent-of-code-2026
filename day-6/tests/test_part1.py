import pytest
from day_6.lib import parse_map, determinate_center

crude_map = """7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"""


def test_parse_map():
    expected = {
        "1": ["3", "4", "6"],
        "2": ["5", "9"],
        "3": ["1", "8"],
        "4": ["1", "9"],
        "5": ["2", "6", "7"],
        "6": ["1", "5", "8", "9"],
        "7": ["5", "8"],
        "8": ["3", "6", "7"],
        "9": ["2", "4", "6"],
    }

    lights_map = parse_map(crude_map)

    assert expected == lights_map


def test_check_center():
    expected = "6"

    lights_map = parse_map(crude_map)

    center = determinate_center(lights_map)

    assert expected == center
