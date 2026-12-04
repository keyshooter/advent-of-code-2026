use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let ids_list = read_to_string("./ids_list.txt").unwrap();

    let mut most_repeated_ids: Vec<&str> = Vec::with_capacity(3);
    let mut less_repeated_ids: Vec<&str> = Vec::with_capacity(3);
    let mut id_repeated = "";

    let mut ids: HashMap<&str, u32> = HashMap::new();

    ids_list.lines().for_each(|line| {
        ids.entry(line)
            .and_modify(|amount| *amount += 1)
            .or_insert(1);
    });

    let mut repetitions = 0;

    for _ in 0..3 {
        for (id, amount) in &ids {
            if *amount > repetitions {
                repetitions = *amount;
                id_repeated = id;
            }
        }

        most_repeated_ids.push(id_repeated);
        _ = &ids.remove(id_repeated);
        id_repeated = "";
        repetitions = 0;
    }

    let mut total = 1;

    for id in &most_repeated_ids {
        let id_num: u32 = id.parse().unwrap();

        total *= id_num;
    }

    println!("The result of the multiplication of the most common ids is: {total}");

    // Part 2

    let mut less_repetitions = u32::MAX;

    for _ in 0..3 {
        for (id, amount) in &ids {
            if *amount < less_repetitions {
                less_repetitions = *amount;
                id_repeated = id;
            }
        }

        less_repeated_ids.push(id_repeated);
        _ = ids.remove(id_repeated);
        id_repeated = "";
        less_repetitions = u32::MAX;
    }

    total = 1;

    for id in &less_repeated_ids {
        let id_num: u32 = id.parse().unwrap();

        total *= id_num;
    }

    println!("The result of the multiplication of the less common ids is: {total}");
}
