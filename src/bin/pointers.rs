fn main() {
    let mut nums = Vec::from([10, 20, 30]);
    let first: *const i32 = nums.as_ptr();
    println!("{}", second_element(first));
    let second: *mut i32 = nums.as_mut_ptr();
    mutate_second_element(second);
    println!("{} {:?}", nums[1], nums);
}

fn mutate_second_element(ptr: *mut i32) {
    unsafe {
        *ptr.add(1) = 99;
    }
}

fn second_element(ptr: *const i32) -> i32 {
    unsafe { *ptr.add(1) }
}
