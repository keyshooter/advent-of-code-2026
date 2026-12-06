import pytest
from day_4.lib import extract_characters, parse_barcodes, minimum_instructions, minimal_instructions_in_barcode


barcodes = """rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"""


def test_parser():
    expected = [
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    ]

    result = parse_barcodes(barcodes)

    assert result == expected


def test_character_counter():
    parsed_barcodes = parse_barcodes(barcodes)

    expected = [
        3, 2, 3,
        3, 1, 0
    ]

    result = []

    for barcode in parsed_barcodes:
        result.append(len(extract_characters(barcode)))

    assert expected == result


def test_minimum_instructions():
    expected = 16

    parsed_barcodes = parse_barcodes(barcodes)

    result = minimum_instructions(parsed_barcodes)

    assert expected == result


def test_valid_quantity():
    expected = [
        3, 2, 5,
        4, 1, 1,
    ]

    result = []

    for b in parse_barcodes(barcodes):
        result.append(minimal_instructions_in_barcode(b))

    assert expected == result
