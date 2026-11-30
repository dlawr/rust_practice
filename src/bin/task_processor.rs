#[path = "task_processor/mod.rs"]
mod task_processor;

use std::error::Error;

use crate::task_processor::parsing::{
    ParseTaskError, find_task, parse_all_tasks, parse_and_find_task, parse_task, parse_tasks,
};
use crate::task_processor::status::Status;
use crate::task_processor::task::{Summary, Task};
use crate::task_processor::task_list::{TaskList, print_items};

fn complete_task(task: &mut Task) {
    task.status = Status::Complete
}

fn is_complete(task: &Task) -> bool {
    // match &task.status {
    //     Status::Complete => true,
    //     Status::InProgress => false,
    //     Status::Pending => false,
    // }
    matches!(task.status, Status::Complete)
}

fn start_task(task: &mut Task) {
    match &task.status {
        Status::Pending => task.status = Status::InProgress,
        _ => {}
    }
}

fn filter_by_status<'a>(tasks: &'a [Task], status: &Status) -> Vec<&'a Task> {
    tasks.iter().filter(|task| task.status == *status).collect()
}

fn print_report(tasks: &[Task], errors: &[ParseTaskError]) {
    println!("{} valid tasks", tasks.len());
    for task in tasks {
        println!(
            "id: {} description: {} status {:?}",
            task.id, task.description, task.status
        );
    }
    println!("{} errors", errors.len());
    for error in errors {
        println!("{}", error);
    }
}

fn main() {
    let tasks = vec![
        "1:Buy groceries",
        "2:Finish Rust exercise",
        "invalid task",
        "3:Read a book",
        "4:Review http://example.com",
        "5:Meeting at 10:30",
    ];
    let valid_tasks = vec![
        "1:Buy groceries",
        "2:Finish Rust exercise",
        "3:Read a book",
        "4:Review http://example.com",
        "5:Meeting at 10:30",
    ];
    let task = parse_task(tasks[0]);
    let mut parsed = parse_tasks(&tasks);

    println!("{:?}", parse_tasks(&tasks));
    println!("{:?}", task);
    println!("{:?}", is_complete(&parsed.0[0]));
    println!("{:?}", find_task(&parsed.0, 4));
    complete_task(&mut parsed.0[0]);
    start_task(&mut parsed.0[1]);
    println!("{:?}", filter_by_status(&parsed.0, &Status::Pending));
    println!("{}", parsed.0[0].summary());
    print_report(&parsed.0, &parsed.1);

    match task {
        Ok(t) => {
            let mut list = TaskList::<Task>::new();
            list.add(t);
            println!("{} {}", list.len(), list.is_empty())
        }
        Err(e) => println!("{:?}", e),
    }

    print_items(&parsed.0);

    let mut list = TaskList::<Task>::new();
    for task in parsed.0 {
        list.add(task);
    }
    list.print_summaries();
    list.print_debug_summaries();
    println!("{:?}", list.summaries());
    println!("{:?}", list.find_by_summary("rust"));
    println!("{:?}", list.find_cloned_by_summary("rust"));
    for task in &mut list {
        task.description.push_str(" (updated)");
    }
    for task in &list {
        println!("{}", task.description);
    }
    for task in list {
        println!("{}", task.description);
    }
    println!("{:?}", parse_task("abc:Buy groceries"));
    let result = parse_task("abc:Buy groceries");

    if let Err(error) = result {
        println!("Error: {}", error);

        if let Some(source) = error.source() {
            println!("Caused by: {}", source);
        }
    }
    println!("line 114");
    println!("{:?}", parse_all_tasks(&tasks));
    println!("{:?}", parse_and_find_task(&valid_tasks, 2));
    println!("{}", "1:Buy groceries".parse::<Task>().unwrap());
    let default_tasks: TaskList<Task> = TaskList::default();
    println!("{} {}", default_tasks.len(), default_tasks);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_task() {
        let result = parse_task("1:Buy groceries");

        assert_eq!(
            result.unwrap(),
            Task {
                id: 1,
                description: "Buy groceries".to_string(),
                status: Status::Pending,
            }
        );
    }

    #[test]
    fn parses_task_with_colons_in_description() {
        let result = parse_task("2:Meeting at 10:30");

        assert_eq!(
            result.unwrap(),
            Task {
                id: 2,
                description: "Meeting at 10:30".to_string(),
                status: Status::Pending,
            }
        );
    }

    #[test]
    fn rejects_missing_separator() {
        let result = parse_task("1 Buy groceries");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_non_numeric_id() {
        let result = parse_task("abc:Buy groceries");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_empty_id() {
        let result = parse_task(":Buy groceries");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_zero_id() {
        let result = parse_task("0:Buy groceries");

        assert!(result.is_err());
    }

    #[test]
    fn rejects_empty_description() {
        let result = parse_task("1:");

        assert!(result.is_err());
    }
}
