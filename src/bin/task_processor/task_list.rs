use std::fmt::{self, Debug};
use std::ops::{Deref, DerefMut, Index, IndexMut};

use crate::task_processor::task::Summary;

#[derive(Default)]
pub(crate) struct TaskList<T> {
    items: Vec<T>,
}

impl<T> TaskList<T> {
    pub(crate) fn new() -> Self {
        Self { items: Vec::new() }
    }
    pub(crate) fn add(&mut self, item: T) {
        self.items.push(item);
    }
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Summary> TaskList<T> {
    pub(crate) fn print_summaries(&self) {
        for task in self.items.iter() {
            println!("{}", task.summary());
        }
    }
    pub(crate) fn summaries(&self) -> Vec<String> {
        self.items.iter().map(|task| task.summary()).collect()
    }
    pub(crate) fn find_by_summary(&self, query: &str) -> Vec<&T> {
        let mut found = Vec::new();
        for item in &self.items {
            if item
                .summary()
                .to_lowercase()
                .contains(&query.to_lowercase())
            {
                found.push(item);
            }
        }
        return found;
    }
}

impl<T: Summary + Debug> TaskList<T> {
    pub(crate) fn print_debug_summaries(&self) {
        for task in self.items.iter() {
            println!("{} {:?}", task.summary(), task);
        }
    }
}

impl<T: Summary + Clone> TaskList<T> {
    pub(crate) fn find_cloned_by_summary(&self, query: &str) -> Vec<T> {
        let mut found = Vec::new();
        for item in &self.items {
            if item
                .summary()
                .to_lowercase()
                .contains(&query.to_lowercase())
            {
                found.push(item.clone());
            }
        }
        return found;
    }
}

impl<'a, T> IntoIterator for &'a TaskList<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl<T> IntoIterator for TaskList<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a mut TaskList<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

impl<T> FromIterator<T> for TaskList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut new_list = TaskList::new();
        for i in iter {
            new_list.items.push(i);
        }
        new_list
    }
}

impl<T> AsRef<[T]> for TaskList<T> {
    fn as_ref(&self) -> &[T] {
        &self.items
    }
}

impl<T> AsMut<[T]> for TaskList<T> {
    fn as_mut(&mut self) -> &mut [T] {
        &mut self.items
    }
}

impl<T> Index<usize> for TaskList<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.items[index]
    }
}

impl<T> IndexMut<usize> for TaskList<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.deref_mut()[index]
    }
}

impl<T> Extend<T> for TaskList<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.items.extend(iter);
    }
}

impl<T> Deref for TaskList<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.items
    }
}

impl<T> DerefMut for TaskList<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.items
    }
}

impl<T: fmt::Display> fmt::Display for TaskList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // write!(
        //     f,
        //     "{}",
        //     self.iter()
        //         .map(|task| format!("{}", task))
        //         .collect::<Vec<String>>()
        //         .join("\n")
        // )
        for (i, task) in self.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", task)?;
        }
        Ok(())
    }
}

pub(crate) fn print_items<T: Summary>(items: &[T]) {
    for item in items {
        println!("{}", item.summary());
    }
}
