def parse_map(crude_map: str) -> dict[str, list[str]]:
    result = {}
    lines = crude_map.split()
    
    for line in lines:
        [key, values] = line.split("-")
        
        if key not in result:
            result[key] = []
        for value in values.split(","):
            result[key].append(value)
            if value not in result:
                result[value] = []
            result[value].append(key)
            result[value] = sorted(result[value])

        result[key] = sorted(result[key])

    return result


def determinate_corner(lights_map: dict[str, list[str]]) -> str:
    root_node = ""

    while not root_node:
        for key, nodes in lights_map.items():
            if len(nodes) == 2:
                root_node = key
                break
    return root_node


def determinate_center(lights_map: dict[str, list[str]]) -> str:
    visited_nodes: set(str) = set()

    root_node = ""

    while not root_node:
        for key, nodes in lights_map.items():
            if len(nodes) == 2:
                root_node = key
                break
    
    visited_nodes.add(root_node)
    current_node = root_node[:]

    print(f"starting node: {current_node}")

    i = 0

    while len(lights_map) > 1:
        print("i: ", i)
        next_node = ""
        nodes = [n for n in lights_map[current_node] if n not in visited_nodes]
        print(f"potential nodes: {nodes}")
        connections = float("inf")

        for node in nodes:
            if len(lights_map[node]) == 4:
                continue
            if len(lights_map[node]) < connections:
                next_node = node
                connections = len(lights_map[node])
        if next_node == "":
            print("found square, reducing space")
            for vnode in visited_nodes:
                lights_map.pop(vnode)
                for k in lights_map.keys():
                    if vnode in lights_map[k]:
                        lights_map[k].remove(vnode)
            visited_nodes.clear()
            print(f"visited nodes: {visited_nodes}")
            print("about to check len")
            if len(lights_map) > 1:
                print("checked len")
                current_node = determinate_corner(lights_map)
            print("is not len", len(lights_map))
            #print(lights_map.keys().get(0))
            i += 1
        else:
            print(f"next node: {next_node}")
            visited_nodes.add(next_node)
            current_node = next_node[:]
            print(f"visited nodes: {visited_nodes}")
    
    return next(iter(lights_map))
