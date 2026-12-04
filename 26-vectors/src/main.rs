fn main() {
    let mut v1 = vec![10, 20, 30];
    let mut v2 = Vec::<i32>::new();

    let mut v4 = Vec::from([10, 20, 30, 40, 50, 60]);

    v1.push(40);
    v2.push(10);
    v4.push(70);
    println!("{:?}", v1);
    println!("{:?}", v2);

    let mut v3 = v1; // It is not a copy rather it is a owership transfer

    v3.push(50);

    let sum = sum_of_elems(&v3);

    println!("sum:{}", sum);

    let sum = sum_of_elems(&v4);

    println!("sum:{}", sum);

    // v1.push(60); // cannot push as the ownership is transffered to v3

    let mut v1 = Vec::from([10, 20, 30, 40, 50]);

    println!("Vec:{:?} Len:{} Cap:{}", v1, v1.len(), v1.capacity());

    v1.push(60);
    println!("Vec:{:?} Len:{} Cap:{}", v1, v1.len(), v1.capacity());
    v1.push(70);
    v1.push(80);
    v1.push(90);
    v1.push(100);
    v1.push(110);
    println!("Vec:{:?} Len:{} Cap:{}", v1, v1.len(), v1.capacity());

    let mut v1 = Vec::new();

    add_rand_elems(&mut v1, 100);
    println!("Vec:{:?} Len:{} Cap:{}", v1, v1.len(), v1.capacity());

    // let mut a = 10;
    // println!(
    //     "a Addr:{:p} Vec Address:{:p} Buffer Ptr:{:p}",
    //     &a,
    //     &v1,         // Vec Header
    //     v1.as_ptr()  // Vec original data
    // );

    // let b = Box::new(100);

    // println!(
    //     "Address of b:{:p} Address of data in b:{:p}",
    //     &b,
    //     b.as_ref() // 0x1036ed540
    // );

    // a Addr:0x16bb1a3ec Vec Address:0x16bb1a340 Buffer Ptr:0x104a1e600
}

// The vec has a header
// Raw Pointer --> Points to the original data, allocated using an allocator on heap memory
// Len --> Usize
// Cap --> Usize
//
fn sum_of_elems(v: &Vec<i32>) -> i64 {
    let mut sum = 0 as i64;

    for e in v {
        sum += *e as i64;
    }

    return sum;
}

fn add_rand_elems(v: &mut Vec<i32>, r: u32) {
    let mut c = 0;
    for _ in 1..=r {
        // println!("Len:{} Cap:{}", v.len(), v.capacity());
        // println!("Hello World");
        v.push(rand::random::<i32>());
    }
}
