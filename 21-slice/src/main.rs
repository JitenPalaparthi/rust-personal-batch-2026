fn main() {
    let mut arr1 = [10, 20, 30, 40, 50];
    let mut arr2 = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

    //let ref_arr1: &mut [i32; 5] = &mut arr1;
    //

    let slice1 = &arr1[0..]; // slice containrs a raw pointer and also len

    let slice2 = &arr1[2..=4];

    let slice3 = &arr1[3..];

    //let slice4 = &arr1[6..];

    let sum = sum_of_arr(arr1);
    println!("sum:{}", sum);

    // let sum = sum_of_arr(arr2); // this does not work
    //println!("sum:{}", sum);

    let sum = sum_of_slice(&arr1);
    println!("sum:{}", sum);

    let sum = sum_of_slice(&arr2);
    println!("sum:{}", sum);

    let slice1 = &mut arr1[0..];

    add_to_slice(slice1, 1000);

    println!("{:?}", arr1);
}

fn sum_of_arr(arr: [i32; 5]) -> i64 {
    let mut sum = 0 as i64;
    for e in arr {
        sum += e as i64;
    }
    return sum;
}

fn sum_of_slice(arr: &[i32]) -> i64 {
    let mut sum = 0 as i64;
    for e in arr {
        sum += *e as i64;
    }
    return sum;
}

fn add_to_slice(arr: &mut [i32], v: i32) {
    for i in 0..arr.len() {
        arr[i] = arr[i] + v;
    }
}
// what is a slice -->
// slice is a reference
// slice is a separete data structure that contains the address and the len
// slice can refer to the part of an array or a vec
// can give that part by using [f..t] index
// the first elements address is stored in the slice raw pointer and it also calculates the len and gives to the len variable inside the slice
