from .lib import (
    extract_characters,
    minimum_instructions,
    parse_barcodes,
    minimal_instructions_in_barcode
)


def execute():
    with open("barcodes.txt", encoding="utf-8") as file_barcodes:
        raw_barcodes = file_barcodes.read()

        barcodes = parse_barcodes(raw_barcodes)
        
        barcode = "".join(barcodes)

        result = minimum_instructions(barcodes)
        result_part2 = minimal_instructions_in_barcode(barcode)

        print(f"the minimum instructions needed are {result}, and in a single strip is {result_part2}")
