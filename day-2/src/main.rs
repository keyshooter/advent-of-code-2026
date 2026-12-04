use std::fs::read_to_string;

fn main() {
    let waypoints: Vec<char> = "roygbv".chars().collect();

    let path: Vec<char> = read_to_string("./path.txt").unwrap().chars().collect();

    let steps = calculate_steps(&waypoints, &path);

    println!("The amount of steps is {steps}");

    let ordered_steps = order_path(&path, &waypoints);

    let steps = calculate_steps(&waypoints, &ordered_steps);

    println!("The amount of ordered steps is {steps}");
}

fn calculate_steps(waypoints: &Vec<char>, path: &Vec<char>) -> i32 {
    let mut steps = 0;
    let mut next_point = &path[0];
    let mut point_index = 0;
    let mut waypoint_index = 1;

    while point_index < path.len() {
        loop {
            let waypoint = &waypoints[waypoint_index];

            steps += 1;

            if waypoint == next_point {
                point_index += 1;
                if point_index == path.len() {
                    break;
                }
                next_point = &path[point_index];
            }

            waypoint_index = (waypoint_index + 1) % waypoints.len();
        }
    }

    steps
}

// Part 2

fn order_path(path: &Vec<char>, waypoints: &Vec<char>) -> Vec<char> {
    let mut ordered_path = Vec::new();

    let mut waypoint_index = 0;
    let mut waypoint = waypoints[waypoint_index];

    while ordered_path.len() < path.len() {
        for point in path {
            if *point == waypoint {
                ordered_path.push(*point);
            }
        }
        if waypoint_index == 0 {
            waypoint_index = waypoints.len() - 1;
        } else {
            waypoint_index -= 1;
        }
        waypoint = waypoints[waypoint_index];
    }

    ordered_path
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_0() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "obbvb".chars().collect();

        assert_eq!(16, calculate_steps(&waypoints, &path));
    }

    #[test]
    fn test_1() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "roygbv".chars().collect();

        assert_eq!(11, calculate_steps(&waypoints, &path));
    }

    #[test]
    fn test_2() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "vbgyor".chars().collect();

        assert_eq!(30, calculate_steps(&waypoints, &path));
    }

    #[test]
    fn test_3() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "vvvvvv".chars().collect();

        assert_eq!(35, calculate_steps(&waypoints, &path));
    }

    // Part 2

    #[test]
    fn test_1_part_2() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "vrvbvg".chars().collect();

        let re_arranged_path: Vec<char> = "rvvvbg".chars().collect();

        let ordered_path = order_path(&path, &waypoints);

        assert_eq!(re_arranged_path, ordered_path);
        assert_eq!(33, calculate_steps(&waypoints, &ordered_path));
    }

    #[test]
    fn test_2_part_2() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "groovyyoyo".chars().collect();

        let ordered_path = order_path(&path, &waypoints);

        assert_eq!(55, calculate_steps(&waypoints, &ordered_path));
    }

    #[test]
    fn test_3_part_2() {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let path: Vec<char> = "roygbvroygbvroygbv".chars().collect();

        let ordered_path = order_path(&path, &waypoints);

        assert_eq!(103, calculate_steps(&waypoints, &ordered_path));
    }
}
