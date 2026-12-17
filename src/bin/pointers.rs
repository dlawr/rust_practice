fn main() {
    let nums = Vec::from([10, 20, 30]);
    let first: *const i32 = nums.as_ptr();
    println!("{}", second_element(first));
}

fn second_element(ptr: *const i32) -> i32 {
    unsafe { *ptr.add(1) }
}
