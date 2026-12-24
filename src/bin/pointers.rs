use std::mem::{align_of, size_of};

struct Measurements {
    a: u8,
    b: u64,
    c: u8,
    d: u32,
}

#[repr(C)]
struct MeasurementsC {
    a: u8,
    b: u64,
    c: u8,
    d: u32,
}

#[repr(C)]
struct OptomizedMeasurementsC {
    b: u64,
    d: u32,
    a: u8,
    c: u8,
}

impl Measurements {
    fn new() -> Self {
        Self {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
        }
    }
}

impl MeasurementsC {
    fn new() -> Self {
        Self {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
        }
    }
}

impl OptomizedMeasurementsC {
    fn new() -> Self {
        Self {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
        }
    }
}

#[repr(C)]
struct Inner {
    a: u8,
    b: u32,
}

#[repr(C)]
struct Outer {
    x: u8,
    inner: Inner,
    y: u8,
}

#[repr(C)]
struct Record {
    id: u8,
    value: u64,
}

fn mutate_second_element(ptr: *mut i32) {
    unsafe {
        *ptr.add(1) = 99;
    }
}

fn second_element(ptr: *const i32) -> i32 {
    unsafe { *ptr.add(1) }
}

fn main() {
    let mut nums = Vec::from([10, 20, 30]);
    let first: *const i32 = nums.as_ptr();
    println!("{}", second_element(first));
    let second: *mut i32 = nums.as_mut_ptr();
    mutate_second_element(second);
    println!("{} {:?}", nums[1], nums);

    let mut nums = vec![10, 20, 30];
    nums.shrink_to_fit();
    let original_ptr = nums.as_mut_ptr();
    let original_capacity = nums.capacity();
    while nums.capacity() == original_capacity {
        nums.push(40);
    }
    println!("Original capacity: {}", original_capacity);
    println!("New capacity:      {}", nums.capacity());
    println!("Original pointer:  {:p}", original_ptr);
    println!("Current pointer:   {:p}", nums.as_ptr());

    let measurement = Measurements::new();
    println!("{}", measurement.a);
    println!(
        "{} {} {} {} {} {}",
        size_of::<Measurements>(),
        align_of::<Measurements>(),
        size_of::<MeasurementsC>(),
        align_of::<MeasurementsC>(),
        size_of::<OptomizedMeasurementsC>(),
        align_of::<OptomizedMeasurementsC>()
    );

    let measurement_c = MeasurementsC::new();
    println!(
        "{:p} {:p} {:p} {:p} {:p}",
        &measurement_c.a, &measurement_c.b, &measurement_c.c, &measurement_c.d, &measurement_c
    );
    println!(
        "{} {} {} {} ",
        measurement_c.a, measurement_c.b, measurement_c.c, measurement_c.d
    );

    let optomized_measurement_c = OptomizedMeasurementsC::new();
    println!(
        "{:p} {:p} {:p} {:p} {:p}",
        &optomized_measurement_c.b,
        &optomized_measurement_c.d,
        &optomized_measurement_c.a,
        &optomized_measurement_c.c,
        &optomized_measurement_c
    );

    let outer = Outer {
        x: 1,
        inner: Inner { a: 2, b: 3 },
        y: 4,
    };
    println!(
        "{} {} {} {} \n {:p} {:p} {:p} {:p}",
        size_of::<Inner>(),
        align_of::<Inner>(),
        size_of::<Outer>(),
        align_of::<Outer>(),
        &outer.x,
        &outer.inner.b,
        &outer.inner.a,
        &outer.y
    );

    let records = vec![
        Record { id: 1, value: 1 },
        Record { id: 1, value: 1 },
        Record { id: 1, value: 1 },
    ];
    println!(
        "{} \n {:p} {:p} {:p} {:p} {:p} {:p}",
        size_of::<Record>(),
        &records[0],
        &records[1],
        &records[2],
        &records[0].value,
        &records[1].value,
        &records[2].value
    );
}
