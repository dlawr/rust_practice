use std::collections::HashMap;

fn word_counts(words: &[String]) -> HashMap<String, usize> {
    let mut count = HashMap::new();
    for word in words.iter() {
        count
            .entry(word.clone())
            .and_modify(|sum| *sum += 1)
            .or_insert(1 as usize);
    }
    count
}

fn main() {
    let words = vec![
        String::from("apple"),
        String::from("banana"),
        String::from("apple"),
    ];
    println!("{:?}", word_counts(&words));
}
