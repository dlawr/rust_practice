use std::collections::{HashMap, HashSet};
use std::mem::drop;

fn word_counts(words: &[String]) -> HashMap<String, usize> {
    let mut count = HashMap::new();
    for word in words.iter() {
        count
            .entry(word.clone())
            .and_modify(|sum| *sum += 1)
            .or_insert(1);
    }
    count
}

// fn group_words(words: &[String]) -> HashMap<char, Vec<String>> {
//     let mut groups = HashMap::new();
//     for word in words.iter() {
//         groups
//             .entry(word.chars().next().unwrap())
//             .and_modify(|list: &mut Vec<String>| list.push(word.clone()))
//             .or_insert_with(|| vec![word.clone()]);
//     }
//     groups
// }

fn group_words<'a>(words: &'a [String]) -> HashMap<char, Vec<&'a str>> {
    let mut groups: HashMap<char, Vec<&'a str>> = HashMap::new();
    for word in words.iter() {
        if let Some(letter) = word.chars().next() {
            groups
                .entry(letter)
                .and_modify(|list| list.push(word.as_str()))
                .or_insert_with(|| vec![word.as_str()]);
        }
    }
    groups
}

fn longest_word<'a>(words: &'a [String]) -> Option<&'a str> {
    let mut longest: &'a str = words.first()?.as_str();
    for word in words[1..].iter() {
        if word.len() > longest.len() {
            longest = word.as_str();
        }
    }
    Some(longest)
}

fn partition_words<'a>(words: &'a [String], min_len: usize) -> (Vec<&'a str>, Vec<&'a str>) {
    let mut over = Vec::new();
    let mut under = Vec::new();
    for word in words.iter() {
        if word.len() >= min_len {
            over.push(word.as_str());
        } else {
            under.push(word.as_str());
        }
    }
    (over, under)
}

fn partition_owned_words(words: Vec<String>, min_len: usize) -> (Vec<String>, Vec<String>) {
    let mut over = Vec::new();
    let mut under = Vec::new();
    for word in words.into_iter() {
        if word.len() >= min_len {
            over.push(word);
        } else {
            under.push(word);
        }
    }
    (over, under)
}

fn uppercase_long_words(words: &mut [String], min_len: usize) {
    for word in words.iter_mut() {
        if word.len() >= min_len {
            *word = word.to_uppercase();
        }
    }
}
//
// fn unique_words(words: Vec<String>) -> Vec<String> {
//     let mut unique = HashMap::new();
//     let mut order = 0;
//     for word in words.into_iter() {
//         unique.entry(word).or_insert_with(|| {
//             order += 1;
//             order
//         });
//     }
//     unique.into_keys().collect()
// }

// fn unique_words(words: Vec<String>) -> Vec<String> {
//     let mut seen = HashSet::new();
//     let mut unique = Vec::new();
//
//     for word in words {
//         if seen.insert(word.clone()) {
//             unique.push(word);
//         }
//     }
//
//     unique
// }

fn unique_words(words: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut unique_idx = HashSet::new();
    let mut unique = Vec::new();

    for (idx, word) in words.iter().enumerate() {
        if seen.insert(word.as_str()) {
            unique_idx.insert(idx);
        }
    }
    drop(seen);

    for (idx, word) in words.into_iter().enumerate() {
        if unique_idx.contains(&idx) {
            unique.push(word);
        }
    }

    unique
}

// fn merge_word_counts(words: Vec<String>, counts: &mut HashMap<String, usize>) {
//     for word in words.into_iter() {
//         counts.entry(word).and_modify(|sum| *sum += 1).or_insert(1);
//     }
// }

fn merge_word_counts(
    words: Vec<String>,
    counts: &mut HashMap<String, usize>,
    initial_count: usize,
) {
    for word in words.into_iter() {
        counts
            .entry(word)
            .and_modify(|sum| *sum += 1)
            .or_insert_with(|| initial_count);
    }
}

fn remove_words(words: Vec<String>, counts: &mut HashMap<String, usize>) {
    for word in words.into_iter() {
        if let Some(count) = counts.get_mut(&word) {
            if *count > 1 {
                *count -= 1;
                continue;
            }
        }
    }
}

fn move_word(from: &mut HashMap<String, usize>, to: &mut HashMap<String, usize>, word: String) {
    if let Some((key, count)) = from.remove_entry(&word) {
        to.entry(key)
            .and_modify(|sum| *sum += count)
            .or_insert(count);
    }
}

fn merge_maps(
    first: HashMap<String, usize>,
    second: HashMap<String, usize>,
) -> HashMap<String, usize> {
    let mut combined = HashMap::new();
    for (k1, v1) in first.into_iter() {
        combined.insert(k1, v1);
    }
    for (k2, v2) in second.into_iter() {
        combined
            .entry(k2)
            .and_modify(|sum| *sum += v2)
            .or_insert(v2);
    }
    combined
}

fn partition_word_counts(
    counts: HashMap<String, usize>,
    threshold: usize,
) -> (HashMap<String, usize>, HashMap<String, usize>) {
    let mut above = HashMap::new();
    let mut below = HashMap::new();
    for (k, v) in counts {
        if v >= threshold {
            above.insert(k, v);
        } else {
            below.insert(k, v);
        }
    }
    (above, below)
}

fn group_word_counts(counts: HashMap<String, usize>) -> HashMap<usize, Vec<String>> {
    let mut sizes: HashMap<usize, Vec<String>> = HashMap::new();
    for (k, v) in counts {
        // if let Some(list) = sizes.get_mut(&v) {
        //     list.push(k);
        // } else {
        //     sizes.insert(v, vec![k]);
        // }
        sizes.entry(v).or_insert_with(Vec::new).push(k);
    }
    sizes
}

fn invert_words(counts: HashMap<String, usize>) -> HashMap<usize, String> {
    let mut reversed: HashMap<usize, String> = HashMap::new();
    for (k, v) in counts.into_iter() {
        if let Some(word) = reversed.get_mut(&v) {
            if *word > k {
                *word = k;
            }
        } else {
            reversed.insert(v, k);
        }
    }
    reversed
}

fn insert_defaults(
    words: Vec<String>,
    mut defaults: HashMap<String, String>,
    results: &mut HashMap<String, String>,
) {
    for word in words.into_iter() {
        if let Some(default) = defaults.remove(&word) {
            results.entry(word).or_insert(default);
        }
    }
}

fn main() {
    let mut words = vec![
        String::from("apple"),
        String::from("banana"),
        String::from("apple"),
        String::from("apple"),
        String::from("banana"),
        String::from("avocado"),
        String::from("blueberry"),
        String::from("cherry"),
        String::from(""),
    ];
    println!("{:?}", word_counts(&words));
    println!("{:?}", group_words(&words));
    println!("{:?}", longest_word(&words));
    println!("{:?}", partition_words(&words, 6));
    uppercase_long_words(&mut words, 6);
    println!("{:?}", words);
    println!("{:?}", partition_owned_words(words, 6));
    let words = vec![
        String::from("apple"),
        String::from("banana"),
        String::from("apple"),
        String::from("apple"),
        String::from("banana"),
        String::from("avocado"),
        String::from("blueberry"),
        String::from("cherry"),
        String::from(""),
    ];
    println!("{:?}", unique_words(words));
    let mut counts = HashMap::from([
        (String::from("apple"), 5usize),
        (String::from("banana"), 3usize),
        (String::from("orange"), 1usize),
    ]);
    let to_add = Vec::from([
        String::from("apple"),
        String::from("orange"),
        String::from("apple"),
        String::from("banana"),
    ]);
    merge_word_counts(to_add, &mut counts, 3);
    println!("{:?}", counts);
    let to_remove = Vec::from([
        String::from("apple"),
        String::from("orange"),
        String::from("orange"),
        String::from("apple"),
        String::from("banana"),
    ]);
    remove_words(to_remove, &mut counts);
    println!("{:?}", counts);
    let mut from = HashMap::from([
        (String::from("apple"), 5usize),
        (String::from("banana"), 3usize),
        (String::from("orange"), 1usize),
    ]);
    move_word(&mut from, &mut counts, String::from("apple"));
    println!("{:?}", counts);
    let merged = merge_maps(from, counts);
    println!("{:?}", merged);
    let (above, below) = partition_word_counts(merged, 6);
    println!("{:?} {:?}", above, below);
    let by_count = group_word_counts(merge_maps(above, below));
    let reversed = invert_words(HashMap::from([
        (String::from("apple"), 5usize),
        (String::from("banana"), 3usize),
        (String::from("orange"), 1usize),
    ]));
    println!("{:?} {:?}", by_count, reversed);
    let defaults = HashMap::from([
        (String::from("apple"), String::from("test1")),
        (String::from("banana"), String::from("test2")),
        (String::from("orange"), String::from("test3")),
    ]);
    let mut results = HashMap::new();
    let default_words = Vec::from([
        String::from("apple"),
        String::from("orange"),
        String::from("orange"),
        String::from("apple"),
        String::from("banana"),
    ]);
    insert_defaults(default_words, defaults, &mut results);
    println!("{:?}", results);
}
