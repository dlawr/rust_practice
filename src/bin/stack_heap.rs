fn assign_values(f: fn(String, i32, Vec<i32>)) {
    let a = String::from("hello");
    let b = 12;
    let c = Vec::<i32>::new();

    println!("{:p} {:p} {}", &a, a.as_ptr(), a);
    println!("{:p} {}", &b, b);
    println!("{:p} {:p} {:?}", &c, c.as_ptr(), c);

    f(a, b, c);

    // println!("{:p} {:p} {}", &a, a.as_ptr(), a);
    println!("{:p} {}", &b, b);
    // println!("{:p} {:p} {:?}", &c, c.as_ptr(), c);
}

fn take_values(a: String, b: i32, c: Vec<i32>) {
    println!("{:p} {:p} {}", &a, a.as_ptr(), a);
    println!("{:p} {}", &b, b);
    println!("{:p} {:p} {:?}", &c, c.as_ptr(), c);
}

fn main() {
    assign_values(take_values);

    let a = String::from("hello");
    let b = a.clone();
    println!("a: {:p}", a.as_ptr());
    println!("b: {:p}", b.as_ptr());
    println!("a capacity: {}", a.capacity());
    println!("b capacity: {}", b.capacity());

    println!("==========lesson break=========");

    let mut values = Vec::new();
    println!("Initial capacity: {}", values.capacity());
    println!("Data address: {:p}", values.as_ptr());
    values.push(10);
    println!("After 1: {}", values.capacity());
    println!("Data address: {:p}", values.as_ptr());
    values.push(20);
    println!("After 2: {}", values.capacity());
    println!("Data address: {:p}", values.as_ptr());
    values.push(30);
    println!("After 3: {}", values.capacity());
    println!("Data address: {:p}", values.as_ptr());
    for _i in 1..5 {
        values.push(10);
        println!("After another: {}", values.capacity());
        println!("Data address: {:p}", values.as_ptr());
    }
    values.reserve(10);
    println!("After reserve: {}", values.capacity());
    println!("Data address: {:p}", values.as_ptr());

    println!("==========lesson break=========");

    let mut values = vec![10, 20, 30, 40];
    values.shrink_to_fit();
    println!("Before: {:p}", values.as_ptr());
    println!("Capacity: {}", values.capacity());
    values.reserve(1000);
    println!("After: {:p}", values.as_ptr());
    println!("Capacity: {}", values.capacity());
    values.shrink_to_fit();
    println!("After: {:p}", values.as_ptr());
    println!("Capacity: {}", values.capacity());
    values.reserve(10000);
    println!("After: {:p}", values.as_ptr());
    println!("Capacity: {}", values.capacity());
    values.shrink_to_fit();
    println!("After: {:p}", values.as_ptr());
    println!("Capacity: {}", values.capacity());
    values.reserve(1000000);
    println!("After: {:p}", values.as_ptr());
    println!("Capacity: {}", values.capacity());

    //     println!("==========lesson break=========");
    //
    //     let mut values = vec![10, 20, 30, 40];
    //     let ptr = values.as_ptr();
    //     println!("Before: {}", unsafe { *ptr });
    //     values.reserve(1000);
    //     println!("After: {} {:p} {:p}", unsafe { *ptr }, ptr, values.as_ptr());
    //     values.reserve(100000);
    //     println!("After: {} {:p} {:p}", unsafe { *ptr }, ptr, values.as_ptr());
    //     println!("{}", unsafe { *values.as_ptr() })

    println!("==========lesson break=========");

    let x = 10;
    let reference = &x;
    let pointer = &x as *const i32;
    println!("Reference: {:p}", reference);
    println!("Pointer: {:p}", pointer);
    println!("Pointer value: {}", unsafe { *pointer });

    let mut x = 10;
    let ptr1: *mut i32 = &mut x;
    let ptr2: *mut i32 = ptr1;
    unsafe {
        *ptr1 = 20;
        *ptr2 = 30;
    }
    println!("{}", x);

    println!("==========lesson break=========");

    let ptr: *const i32;
    {
        let x = 42;
        ptr = &x as *const i32;
    }
    unsafe {
        println!("{}", *ptr);
    }

    let mut x: i32 = 10;
    let y: *mut i32 = &mut x;
    let z = y;
    unsafe {
        *z = 25;
        *y = 50;
    }
    println!("{}", x);

    let mut x = 10;
    let x_ptr = get_pointer(&mut x);
    unsafe {
        *x_ptr = 99;
    }
    println!("{}", x);
}

fn get_pointer(x: &mut i32) -> *mut i32 {
    let ptr: *mut i32 = x;
    ptr
}
