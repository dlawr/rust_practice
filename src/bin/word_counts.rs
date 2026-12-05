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

fn group_words(words: &[String]) -> HashMap<char, Vec<String>> {
    let mut groups = HashMap::new();
    for word in words.iter() {
        groups
            .entry(word.chars().next().unwrap())
            .and_modify(|list: &mut Vec<String>| list.push(word.clone()))
            .or_insert_with(|| vec![word.clone()]);
    }
    groups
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
    ];
    println!("{:?}", word_counts(&words));
    println!("{:?}", group_words(&words));
}
