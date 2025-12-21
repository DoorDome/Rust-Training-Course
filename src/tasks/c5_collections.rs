// This chapter is dedicated to some collections: vectors, strings and hash maps

use std::collections::{HashMap, HashSet};

// VECTORS
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `second_largest(vec: &[i32]) -> Option<i32>` that returns the second largest
// element in the array. If the array has fewer than 2 elements, return `None`.

pub fn second_largest(vec: &[i32]) -> Option<i32> {
    let mut first: Option<i32> = None;
    let mut second: Option<i32> = None;

    for &v in vec {
        match first {
            None => first = Some(v),
            Some(l) if v > l => {
                second = first;
                first = Some(v);
            },
            Some(l) if v < l => {
                if second.map_or(true, |s| v > s) {
                    second = Some(v);
                }
            },
            _ => {},
        }
    }

    second
}

// ----- 2 --------------------------------------
// Write a function `longest_increasing_subsequence(vec: &[i32]) -> Vec<i32>`` that finds the
// longest strictly increasing subsequence (not necessarily contiguous) in the array.
//
// For the simplicity, assume that there is only one longest increasing subsequence.

pub fn longest_increasing_subsequence(init_sequence: &[i32]) -> Vec<i32> {
    let len = init_sequence.len();
    if len == 0 {
        return vec![];
    }

    let mut dp = vec![1; len];
    let mut prev = vec![None; len];

    for i in 0..len {
        for j in 0..i {
            if init_sequence[j] < init_sequence[i] && dp[j] + 1 > dp[i] {
                dp[i] = dp[j] + 1;
                prev[i] = Some(j);
            }
        }
    }

    let mut best = 0;
    for i in 1..len {
        if dp[i] > dp[best] {
            best = i;
        }
    }

    let mut seq = Vec::new();
    let mut cur = Some(best);
    while let Some(i) = cur {
        seq.push(init_sequence[i]);
        cur = prev[i];
    }

    seq.reverse();
    seq
}

// STRINGS
// ================================================================================================

// ----- 3 --------------------------------------
// Write a function `reverse_words(sentence: &str) -> String` that reverses the order of words in a
// sentence but does not reverse the characters inside each word.

pub fn reverse_words(sentence: &str) -> String {
    sentence.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

// ----- 4 --------------------------------------
// Write a function `normalize_and_capitalize(sentence: &str) -> String` that:
// - Trims extra spaces at the beginning and end.
// - Converts multiple spaces between words into a single space.
// - Makes the first letter of every word uppercase, and every other letter lowercase, for example
//   "пРеВеД МеДвЕд -> Превед Медвед"

pub fn normalize_and_capitalize(sentence: &str) -> String {
    sentence
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            let first = chars.next();

            match first {
                Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str().to_lowercase()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// HASH SET
// ================================================================================================

// ----- 5 --------------------------------------
// Write a function `unique_chars(s: &str) -> bool` that returns true if a string has all unique
// characters (ignoring case), and false otherwise.

pub fn unique_chars(s: &str) -> bool {
    let mut chars = HashSet::new();

    for c in s.chars().map(|c| c.to_ascii_lowercase()) {
        if chars.contains(&c) {
            return false;
        }
        chars.insert(c);
    }

    true
}

// HASH MAP
// ================================================================================================

// ----- 6 --------------------------------------
// Write a function `top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32>` that returns the `k` most
// frequent numbers in the vector. If `k` is greater than the total number of unique elements in the
// vector, return all of them.

pub fn top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32> {
    let mut freq = HashMap::new();

    for num in nums {
        *freq.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, i32)> = freq.into_iter().collect();
    pairs.sort_by(|lhs, rhs| rhs.1.cmp(&lhs.1));

    pairs.into_iter().take(k).map(|(num, _)| num).collect()
}
