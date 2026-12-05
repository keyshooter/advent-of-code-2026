use std::fs::read_to_string;

fn main() {
    let forest = read_to_string("./forest.txt").unwrap();

    let forest = parse_forest(&forest.to_string());

    let squares = calculate_squares(&forest);

    let rotated_squares = calculate_rotated_squares(&forest);

    println!("found {squares} squares");
    println!("found {rotated_squares} rotated");
    println!("total squares: {}", squares + rotated_squares);
}

fn parse_forest(forest: &str) -> Vec<Vec<char>> {
    let mut parsed: Vec<Vec<char>> = Vec::new();

    forest.lines().for_each(|line| {
        let mut parsed_line: Vec<char> = Vec::new();

        for c in line.chars() {
            parsed_line.push(c);
        }

        parsed.push(parsed_line);
    });

    parsed
}

fn calculate_squares(forest: &Vec<Vec<char>>) -> u32 {
    let mut result: u32 = 0;

    let tree_mark = '#';

    for (i, row) in forest.iter().enumerate() {
        let mut distance: usize;
        let mut start_point = usize::MAX;
        let mut end_point = usize::MAX;

        let tree_quantity = row.iter().filter(|&c| *c == tree_mark).count();

        let mut trees_checked: Vec<usize> = Vec::with_capacity(tree_quantity);

        while trees_checked.len() < tree_quantity {
            for (j, cell) in row.iter().enumerate() {
                if *cell != tree_mark {
                    continue;
                }

                if trees_checked.contains(&j) {
                    continue;
                }

                if start_point != usize::MAX {
                    end_point = j;
                } else {
                    start_point = j;
                    trees_checked.push(start_point);
                }

                if end_point == usize::MAX {
                    continue;
                }

                distance = end_point - start_point;

                if (distance + i) < forest.len() {
                    if forest[i + distance][start_point] == tree_mark
                        && forest[i + distance][end_point] == tree_mark
                    {
                        result += 1;
                    }
                }
                end_point = usize::MAX;
            }

            start_point = usize::MAX;
            end_point = usize::MAX;
        }
    }

    result
}

// Part 2

fn calculate_rotated_squares(forest: &Vec<Vec<char>>) -> u32 {
    let mut squares = 0;

    let tree_mark = '#';

    for (i, row) in forest.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell != tree_mark {
                continue;
            }

            for (k, next_row) in forest.iter().enumerate() {
                if k <= i {
                    continue;
                }

                for (m, next_col) in next_row.iter().enumerate() {
                    if m <= j {
                        continue;
                    }

                    if *next_col != tree_mark {
                        continue;
                    }

                    let offset_x = k - i;
                    let offset_y = m - j;

                    if (i + offset_y) >= forest.len()
                        || offset_x > j
                        || (k + offset_y) >= forest.len()
                    {
                        continue;
                    }

                    if forest[i + offset_y][j - offset_x] == tree_mark
                        && forest[k + offset_y][m - offset_x] == tree_mark
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_square_test_0() {
        let forest = "#...#
.....
.....
.....
#...#";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn one_square_test_1() {
        let forest = ".#..#
.....
.....
.#..#
.....";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn one_square_test_2() {
        let forest = ".....
.....
.##..
.##..
.....";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn one_square_test_3() {
        let forest = "#.###
.##.#
##.##
.#.#.
.##.#";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn two_square_test_0() {
        let forest = "#..#
.##.
.##.
#..#";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(2, squares);
    }

    #[test]
    fn two_square_test_1() {
        let forest = "#...#
.....
..#.#
.....
#.#.#";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(2, squares);
    }

    #[test]
    fn two_square_test_2() {
        let forest = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(2, squares);
    }

    #[test]
    fn two_square_test_3() {
        let forest = ".##..
.##.#
.....
#.##.
..##.";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(2, squares);
    }

    #[test]
    fn five_square() {
        let forest = "#.#.#
.....
#.#.#
.....
#.#.#";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(5, squares);
    }

    #[test]
    fn squares_30() {
        let forest = "#####
#####
#####
#####
#####";

        let forest: Vec<Vec<char>> = parse_forest(forest);

        let squares = calculate_squares(&forest);

        assert_eq!(30, squares);
    }

    // Part 2

    #[test]
    fn rotated_one_square_test_0() {
        let forest = ".#...
....#
.....
#....
...#.";

        let forest = parse_forest(forest);

        let squares = calculate_rotated_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn rotated_one_square_test_1() {
        let forest = "..#..
.....
#...#
.....
..#..";

        let forest = parse_forest(forest);

        let squares = calculate_rotated_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn rotated_one_square_test_2() {
        let forest = "....#..
.......
#......
.......
......#
.......
..#....";

        let forest = parse_forest(forest);

        let squares = calculate_rotated_squares(&forest);

        assert_eq!(1, squares);
    }

    #[test]
    fn rotated_six_squares_adding_normals() {
        let forest = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        let forest = parse_forest(forest);

        let squares = calculate_squares(&forest);
        let rotated_squares = calculate_rotated_squares(&forest);

        assert_eq!(6, squares + rotated_squares);
    }

    #[test]
    fn rotated_six_squares() {
        let forest = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        let forest = parse_forest(forest);

        let squares = calculate_rotated_squares(&forest);

        assert_eq!(6, squares);
    }

    #[test]
    fn five_squares() {
        let forest = "#.###
.##.#
##.##
.#.#.
.##.#";

        let forest = parse_forest(forest);

        let squares = calculate_squares(&forest);
        let rotate_squares = calculate_rotated_squares(&forest);

        assert_eq!(5, squares + rotate_squares);
    }

    #[test]
    fn heckton_squares_196() {
        let forest = "#######
#######
#######
#######
#######
#######
#######";

        let forest = parse_forest(forest);

        let squares = calculate_squares(&forest);
        let rotated_squares = calculate_rotated_squares(&forest);

        assert_eq!(196, squares + rotated_squares);
    }
}
