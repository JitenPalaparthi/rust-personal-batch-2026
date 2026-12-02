fn main() {
    // array is a fixed size collection of elements of a same datatype

    let mut arr1: [i32; 5] = [10, 20, 30, 40, 50];

    println!("{:?}", arr1);

    arr1[0] = 100;
    println!("{:?}", arr1);

    let mut sum = 0;

    for e in arr1 {
        sum += e;
    }
    println!("sum:{}", sum);

    let sum = sum_of_array(arr1);
    println!("sum:{}", sum);
    arr1[1] = 200; // when the ownership of arr is transffered to a func how can still the arr be used here?
    // since arr is a stack allocare, generally copy trait is implemented so arr and the arr that is passed to the func are different
    println!("{:?}", arr1);

    add_to_array(arr1, 10);

    println!("{:?}", arr1); // nothing changes, when an array is passed to a func, it is a copy of the origin array not that array

    add_to_array_mut_ref(&mut arr1, 100);

    println!("{:?}", arr1); // nothing changes, when an array is passed to a func, it is a copy of the origin array not that array

    let mut arr2: [i32; 10] = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

    // let sum = sum_of_array(arr2);
}

fn add_to_array(mut arr: [i32; 5], v: i32) {
    for i in 0..arr.len() {
        arr[i] = arr[i] + v;
    }
}

fn add_to_array_mut_ref(arr: &mut [i32; 5], v: i32) {
    for i in 0..arr.len() {
        arr[i] = arr[i] + v;
    }
}

fn sum_of_array(arr: [i32; 5]) -> i64 {
    let mut sum = 0 as i64;

    for e in arr {
        sum += e as i64;
    }
    return sum;
}
