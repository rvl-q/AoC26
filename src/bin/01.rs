use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2025::*;
use std::collections::HashMap;
use itertools::Itertools;

const DAY: &str = "01"; // DOne: Fill the day
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"; // DOne: Add the test input

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        // TODO: Solve Part 1 of the puzzle
        // let answer = 42; //reader.lines().flatten().count();
        // let lin = reader.lines();
        let mut ints: Vec<u32> = Vec::new();
        // let mut rights: Vec<i32> = Vec::new();
        for line in reader.lines() {
            match line {
                std::result::Result::Ok(l) => {
                    //let parts: Vec<&str> = l.split("   ").collect();
                    ints.push(l.parse()?);
                    // rights.push(parts[1].parse()?);
                },
                Err(e) => {
                    println!("oh no: {}", e);
                }
            }
        }
        ints.sort();
        println!("Ints : {:?}", ints);
        let mut hm :HashMap<u32, u32>  = HashMap::new();
        for i in ints {
            if ( !(hm.contains_key(&i)) ){
                hm.insert(i, 1);
            } else {
                hm.insert(i, 1 + hm.get(&i).unwrap());
            }
        }
        println!("HashMap : {:?}", hm);
        let mut count_vec: Vec<_> = hm.iter().collect();
        println!("As vec : {:?}", count_vec);
        count_vec.sort_by(|a, b| b.1.cmp(a.1));
        println!("As sorted vec : {:?}", count_vec);

        let answer = 0 + count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
        // rights.sort();

        Ok(answer.try_into().unwrap()  )
    }

    // DOne: Set the expected answer for the test input
    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut ints: Vec<u32> = Vec::new();
        for line in reader.lines() {
            match line {
                std::result::Result::Ok(l) => {
                    ints.push(l.parse()?);
                },
                Err(e) => {
                    println!("oh no: {}", e);
                }
            }
        }
        ints.sort();
        let mut hm :HashMap<u32, u32>  = HashMap::new();
        for i in ints {
            if ( !(hm.contains_key(&i)) ){
                hm.insert(i, 1);
            } else {
                hm.insert(i, 1 + hm.get(&i).unwrap());
            }
        }
        let mut count_vec: Vec<_> = hm.iter().collect();
        count_vec.sort_by(|a, b| b.1.cmp(a.1));

        println!("Result = {}", count_vec.len());
        let cvl = count_vec.len() - 1;
        println!("CVL = {}", cvl);

        let answer = 0 + count_vec[cvl].0 * count_vec[cvl - 1].0 * count_vec[cvl - 2].0;

        Ok(answer.try_into().unwrap()  )
    }

    assert_eq!(193050, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
