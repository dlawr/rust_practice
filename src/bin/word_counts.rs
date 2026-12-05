use std::collections::HashMap;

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
    if words.len() == 0 {
        return None;
    } else {
        let mut longest: &'a str = "";
        for word in words.iter() {
            if word.len() > longest.len() {
                longest = word.as_str();
            }
        }
        Some(longest)
    }
}

fn main() {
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
    println!("{:?}", word_counts(&words));
    println!("{:?}", group_words(&words));
    println!("{:?}", longest_word(&words));
}
