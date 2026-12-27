#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone)]
struct User {
    name: String,
    age: u32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:p} {:p}", &a, &b);

    let a = User {
        name: String::from("Dan"),
        age: 30,
    };
    let b = a.clone();
    println!(
        "{} {} {:p} {:p} {:p} {:p}",
        a.name,
        b.name,
        a.name.as_ptr(),
        b.name.as_ptr(),
        &a.name,
        &b.name
    );
}
