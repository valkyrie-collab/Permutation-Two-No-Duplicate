use std::{
    io::{
        self,
        Write,
    },
    collections::{
        HashSet,
    },
};

fn get_permutation(arr: &[i32], idx: usize, mut sig: bool, per_arr: &mut Vec<Vec<i32>>, temp_arr: &mut Vec<i32>, visited: &mut [bool]) {

    if idx == arr.len() {
        per_arr.push(Vec::clone(&temp_arr));
        return;
    }

    for xi in 0..arr.len() {

        if visited[xi] {
            continue;
        }

        if sig {

            if xi < arr.len() - 1 && arr[xi] == arr[xi + 1] {
                sig = true;
            } else {
                sig = false;
            }

            continue;
        }

        visited[xi] = true;
        temp_arr.push(arr[xi]);
        get_permutation(arr, idx + 1, sig, per_arr, temp_arr, visited);

        if xi < arr.len() - 1 && arr[xi] == arr[xi + 1] {
            sig = true;
        } else {
            sig = false;
        }

        temp_arr.pop();
        visited[xi] = false;
    }
}

fn merge(arr: &mut [i32], left: i32, right: i32, mid: i32) {
    let len_one: usize = (mid - left + 1) as usize;
    let len_two: usize = (right - mid) as usize;

    let mut arr_one: Vec<i32> = vec![-1; len_one];
    let mut arr_two: Vec<i32> = vec![-1; len_two];

    for xx in 0..len_one {
        arr_one[xx] = arr[left as usize + xx];
    }

    for xy in 0.. len_two {
        arr_two[xy] = arr[mid as usize + xy + 1];
    }

    let mut xx: usize = 0;
    let mut xy: usize = 0;
    let mut xz: usize = left as usize;

    while xx < len_one && xy < len_two {

        if arr_one[xx] < arr_two[xy] {
            arr[xz] = arr_one[xx];
            xx += 1;
        } else {
            arr[xz] = arr_two[xy];
            xy += 1;
        }

        xz += 1;
    }

    while xx < len_one {
        arr[xz] = arr_one[xx];
        xx += 1;
        xz += 1;
    }

    while xy < len_two {
        arr[xz] = arr_two[xy];
        xy += 1;
        xz += 1;
    }
}

fn local_sort(arr: &mut [i32], left: i32, right: i32) {

    if left >= right {
        return;
    }

    let mid: i32 = left + (right - left) / 2;

    local_sort(arr, left, mid);
    local_sort(arr, mid + 1, right);
    merge(arr, left, right, mid);
}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the size of the array: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let mut arr: Vec<i32> = vec![-1; size];

    println!("Enter the elements of array below: ");

    for xi in 0..size {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();
        arr[xi] = if let Ok(x) = buf.trim().parse() {x} else {-1};
    }

    // let arr: Vec<i32> = vec![1, 1, 2];
    local_sort(&mut arr, 0, (size - 1) as i32);
    let size: usize = arr.len();
    let mut per_arr: Vec<Vec<i32>> = Vec::new();
    let mut temp_arr: Vec<i32> = Vec::with_capacity(size);
    let mut visited: Vec<bool> = vec![false; size];

    get_permutation(&arr, 0, false, &mut per_arr, &mut temp_arr, &mut visited);

    println!("{:?}", per_arr);
}
