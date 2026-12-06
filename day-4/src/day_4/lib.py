def parse_barcodes(barcodes: str) -> list[str]:
    return [line for line in barcodes.split("\n") if len(line) > 0]


def extract_characters(barcode: str) -> list[str]:
    characters = []

    for c in barcode:
        if c not in characters and c != "?":
            characters.append(c)

    return characters


def minimum_instructions(barcodes: list[str]) -> int:
    result = 0

    for barcode in barcodes:
        characters = extract_characters(barcode)
        minimum_chars = len(characters)

        result += minimal_instructions_in_barcode(barcode)

    return result


def minimal_instructions_in_barcode(barcode: str) -> int:
    result = 0

    valid_found = False

    characters = extract_characters(barcode)
    minimum_chars = len(characters)

    if minimum_chars <= 1:
        return 1

    while not valid_found:
        base_section = barcode[:minimum_chars]
        validate_section = barcode[minimum_chars:]

        collision_detected = False

        for i in range(0, len(validate_section), minimum_chars):
            valid_end = min(i + minimum_chars, len(validate_section))

            check_portion = validate_section[i:valid_end]

            min_length = min(len(base_section), len(check_portion))

            for j in range(min_length):
                if base_section[j] == "?" and check_portion[j] != "?":
                    base_section = base_section[:j] + check_portion[j] + base_section[j+1:]
                    continue
                if check_portion[j] == "?":
                    continue
                if base_section[j] != check_portion[j]:
                    collision_detected = True
                    break
            
            if collision_detected:
                break
            
        if not collision_detected:
            valid_found = True
            result += minimum_chars

        minimum_chars += 1

        if minimum_chars > len(barcode) and not valid_found:
            raise Exception("not valid solution found")

    return result
