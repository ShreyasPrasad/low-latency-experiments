use std::time::Instant;

use crate::binary_search::{Search, BinarySearchV1, LinearSearch};
mod binary_search;

const LENGTH: u32 = 100000;

fn main() {
    let nums = generate_sorted_nums(LENGTH);
    let target = 2000;
    let impls: [&dyn Search; 2] = [&LinearSearch, &BinarySearchV1];
    for binary_search_impl in impls {
        println!("Running {}...", binary_search_impl.name());
        let start = Instant::now();
        binary_search_impl.search(&nums, target);
        let duration = start.elapsed(); 
        println!("{}: {:?} nanoseconds", binary_search_impl.name(), duration.as_nanos());
    }
}

fn generate_sorted_nums(length: u32) -> Vec<u32> {
    let mut nums = Vec::new();
    for i in 0..length {
        nums.push(i);
    }
    nums
}