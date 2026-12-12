use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

use clap::Parser;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of file to search
    filename: String,
    /// Name of the person to greet
    search_string: String,
}

fn main() {
    let args = Args::parse();

    let _ = search_file(&args.filename, &args.search_string);
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn search_file(filename: &str, pattern: &str) -> std::io::Result<()> {
    if let Ok(lines) = read_lines(filename) {
        // Consumes the iterator, returns an (Optional) String
        for (mut index, line) in lines.map_while(Result::ok).enumerate() {
            if let Some(search_result) = search(&line, pattern) {
                let match_count = search_result.len();

                index += 1;
                println!(
                    "Line: {index}; search_result: {match_count}; search_result: {search_result:?}"
                );
            };
        }
    }

    Ok(())
}

fn search(text: &str, pattern: &str) -> Option<Vec<String>> {
    let pattern_length = pattern.chars().count();
    let text_length = text.chars().count();
    let mut matched_text: Vec<String> = Vec::new();
    let mut char_index = pattern_length - 1;

    while char_index < text_length {
        let mut still_matching = true;

        let mut pattern_index = 0;

        let mut matched_pattern = String::new();

        while still_matching && pattern_index < pattern_length {
            let Some(next_pattern_char) = pattern.chars().nth(pattern_length - 1 - pattern_index)
            else {
                break;
            };

            let Some(next_text_char) = text.chars().nth(char_index - pattern_index) else {
                break;
            };

            still_matching = next_pattern_char == next_text_char;

            if still_matching {
                matched_pattern.insert(0, next_text_char);
            }
            // println!(
            //     "still_matching: {still_matching}; next_pattern_char: {next_pattern_char}; next_text_char: {next_text_char}; pattern: {pattern}"
            // );

            pattern_index += 1;
        }

        if still_matching {
            // println!("matched_pattern: {matched_pattern}");

            matched_text.push(matched_pattern);
        }

        char_index += pattern_length;
    }

    if matched_text.is_empty() {
        None
    } else {
        Some(matched_text)
    }
}
