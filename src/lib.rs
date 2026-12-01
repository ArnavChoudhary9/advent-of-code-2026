use std::fs;
use std::fmt::Debug;
use std::str::FromStr;


/// Reads the contents of a file and returns it as a String.
pub fn read_file(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        panic!("Failed to read file '{}': {}", path, e);
    })
}

/// Reads the input for a specific day from the `input` directory.
pub fn read_input_day(day: u8) -> String {
    let path = format!("{}/input/day{:02}.txt", env!("CARGO_MANIFEST_DIR"), day);
    read_file(&path)
}

/// Parses each line of the input into a `T`.
pub fn lines<T>(input: &str) -> Vec<T>
where
    T: FromStr,
    T::Err: Debug,
{
    input
        .lines()
        .map(|line| {
            line.parse()
                .unwrap_or_else(|e| panic!("could not parse {line:?}: {e:?}"))
        })
        .collect()
}
