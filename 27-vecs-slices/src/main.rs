fn main() {
    let mut arr1 = [10, 20, 30, 40, 50];

    println!("address of 0th elem of an arr:{:p}", &arr1[0]); //0x16d88648c

    let slice1 = &mut arr1[0..=3];

    //let msg: &str = "Hello World!";

    println!(
        "address of the slice:{:p} address of data :{:p}",
        &slice1,
        slice1.as_ptr()
    );
    slice1[0] = 10000;

    println!("{:?}", arr1);

    let mut vec1 = vec![10, 20, 30, 40, 50];

    let slice1 = &mut vec1[0..=3];

    slice1[0] = 100000;

    println!("{:?}", vec1);

    vec1.push(60);
    vec1.push(70);
    vec1.push(80);
    //slice1[0] = 213123;

    let sum = sum_of_elems(&vec1);
    println!("sum:{}", sum);

    let sum = sum_of_elems(&arr1);
    println!("sum:{}", sum);

    let msg: &str = "Hello World!";
    let len = get_len(msg);
    println!("len:{}", len);

    let msg: String = "Hello World!".to_string();
    let len = get_len(&msg);
    println!("len:{}", len);

    let mut arr1 = [10, 20, 30, 40, 50];

    add_x_to_elems(&mut arr1[..], 100);
    println!("{:?}", arr1);

    let mut vec1 = vec![10, 20, 30, 40, 50];

    add_x_to_elems(&mut vec1[..], 100);
    println!("{:?}", vec1);
}
// Slice Header
// Raw Ptr -> Points to the original data ,
// Len -> usize

fn sum_of_elems(v: &[i32]) -> i64 {
    let mut sum = 0 as i64;

    for e in v {
        sum += *e as i64;
    }
    return sum;
}

fn get_len(s: &str) -> u64 {
    return s.len() as u64;
}

fn add_rand_elems(v: &mut Vec<i32>, r: u32) {
    let mut c = 0;
    for _ in 1..=r {
        // println!("Len:{} Cap:{}", v.len(), v.capacity());
        // println!("Hello World");
        v.push(rand::random::<i32>());
    }
}

fn add_x_to_elems(v: &mut [i32], x: i32) {
    for e in v {
        *e = *e + x;
    }
}
