// Our trait for the different implementations of BinarySearch
pub trait Search {
    fn name(&self) -> &'static str;
    fn search(&self, nums: &[u32], target: u32) -> Option<u32>;
}

// Different implementations of BinarySearch that we wish to benchmark
pub struct LinearSearch;
pub struct BinarySearchV1;

impl Search for LinearSearch {
    fn name(&self) -> &'static str {
        "LinearSearch"
    }

    fn search(&self, nums: &[u32], target: u32) -> Option<u32> {
        let len = nums.len();
        for i in 0..len {
            if nums[i] == target {
                return Some(i as u32);
            }
        }
        None
    }
}

impl Search for BinarySearchV1 {
    fn name(&self) -> &'static str {
        "BinarySearchV1"
    }

    fn search(&self, nums: &[u32], target: u32) -> Option<u32> {
        let mut low = 0;
        let mut high = nums.len() - 1;
        while low <= high {
            let mid = (low + high) / 2;
            if nums[mid] == target {
                return Some(mid as u32);
            } else if nums[mid] < target {
                low = mid + 1;
            } else {
                high = mid - 1;
            }
        }
        None
    }
}
