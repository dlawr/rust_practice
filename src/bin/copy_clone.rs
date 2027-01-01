use std::cmp::Ordering;
use std::ops::Add;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.x != other.x {
            Some(self.x.cmp(&other.x))
        } else {
            Some(self.y.cmp(&other.y))
        }
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

#[derive(Debug)]
struct ClonePoint {
    x: i32,
    y: i32,
    label: String,
}

impl Clone for ClonePoint {
    fn clone(&self) -> Self {
        ClonePoint {
            x: self.x,
            y: self.y,
            label: self.label.clone(),
        }
    }
}

#[derive(Clone)]
struct User {
    name: String,
    age: u32,
}

struct Example {
    a: i32,
    b: String,
    c: i32,
}

#[repr(C)]
struct CExample {
    a: i32,
    b: String,
    c: i32,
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

    let example = Example {
        a: 1,
        b: String::from("a"),
        c: 2,
    };
    let c_example = CExample {
        a: 1,
        b: String::from("a"),
        c: 2,
    };
    println!(
        "{:p} {:p} {:p} {:p} {:p} {:p} {:p} {:p}",
        &example,
        &example.a,
        &example.b,
        &example.b.as_ptr(),
        &c_example,
        &c_example.a,
        &c_example.b,
        &c_example.b.as_ptr()
    );

    let c = ClonePoint {
        x: 1,
        y: 2,
        label: String::from("test"),
    };
    let d = c.clone();
    println!("{:p} {:p} {:?} {:?}", &c, &d, c, d);

    let e = Point { x: 4, y: 5 };
    let f = Point { x: 4, y: 5 };
    let g = Point { x: 1, y: 2 };
    println!("{} {}", e == f, g == e);

    println!(
        "{} {}",
        Point { x: 1, y: 5 } < Point { x: 2, y: 0 },
        Point { x: 2, y: 3 } < Point { x: 2, y: 4 }
    );

    let a = Point { x: 2, y: 3 };
    let b = Point { x: 4, y: 5 };

    let c = a + b;

    println!("{} {:?}", c == Point { x: 6, y: 8 }, c);
}
