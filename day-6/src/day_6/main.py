from .lib import (
    parse_map,
    determinate_center,
)


def execute():
    with open("input.txt", encoding="utf-8") as f:
        text = f.read()

        lights_map = parse_map(text)

        center = determinate_center(lights_map)

        print(f"the center is: {center}")
