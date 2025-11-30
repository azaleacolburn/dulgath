use clap::{Parser, command};
use std::{collections::HashMap, path::PathBuf};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    file_one: PathBuf,
    file_two: PathBuf,
}

fn main() -> Result<String> {
    let cli = Cli::parse();
    let one = std::fs::read(cli.file_one)?;
    let two = std::fs::read(cli.file_two)?;

    println!("Hello, world!");
}

struct DifferenceData {
    other_line: usize,
    similarity_score: usize,
}

fn diff(one: &[&[char]], two: &[&[char]]) {
    // They represent the most similar lines for each one and two
    let mut best_matches = HashMap::<usize, DifferenceData>::new();
    one.iter().enumerate().for_each(|(i, original_line)| {
        two.iter().enumerate().for_each(|(j, updated_line)| {
            let str = longest_shared_substring(&original_line, &updated_line);
            best_matches
                .entry(i)
                .and_modify(|old_data| {
                    if old_data.similarity_score < str.len() {
                        old_data.similarity_score = str.len();
                        old_data.other_line = j;
                    }
                })
                .or_insert(DifferenceData {
                    other_line: j,
                    similarity_score: str.len(),
                });
        });
    });
}

fn longest_shared_substring(one: &[char], two: &[char]) -> Vec<char> {
    let mut table: Vec<Vec<usize>> = (0..one.len() + 1)
        .map(|_| (0..two.len() + 1).map(|_| 0).collect())
        .collect();

    let mut longest_length = 0;
    let mut end_index = 0;

    for i in 1..one.len() + 1 {
        for j in 1..two.len() + 1 {
            if one[i - 1] == two[i - 1] {
                table[i][j] = table[i - 1][j - 1] + 1;

                if table[i][j] > longest_length {
                    longest_length = table[i][j];
                    end_index = i;
                }
            } else {
                table[i][j] = 0;
            }
        }
    }

    one[end_index - longest_length..end_index].to_vec()
}
