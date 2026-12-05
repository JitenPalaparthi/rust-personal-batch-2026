use std::collections::HashMap;

fn main() {
    let mut map: HashMap<i32, String> = HashMap::new();
    println!("Len:{} Cap:{}", map.len(), map.capacity());

    map.insert(101, "Jiten".to_string());
    map.insert(102, "Sai".to_string());
    map.insert(103, "Priya".to_string());
    map.insert(104, "Ravi".to_string());
    println!("Len:{} Cap:{}", map.len(), map.capacity());

    let value = map.get(&104);

    match value {
        None => println!("key does not exist"),
        Some(v) => println!("{}", v),
    }

    let value = map.get(&103);

    if let Some(v) = value {
        println!("{}", v);
    } else {
        println!("Key does not exist");
    }

    // map is not orderd, elements would not be fetched in the order of insert
    for (k, v) in &map {
        println!("Key:{k} Value:{v}");
    }

    let result = map.remove(&104);

    if let Some(v) = result {
        println!("Success fully deleted the following key: {}", v);
    } else {
        println!("Key does not exist");
    }

    println!("After remove");

    for (k, v) in &map {
        println!("Key:{k} Value:{v}");
    }

    map.clear(); // clears all keys and values Keeps the allocated memory for reuse.

    println!("after clear the map");

    println!("map:{:?} Len:{} Cap:{}", map, map.len(), map.capacity());

    // create another map for load factor

    let mut map = HashMap::new();
    println!("Len:{} Cap:{}", map.len(), map.capacity());

    for i in 1..=16 {
        map.insert(i, i * 10); // K: i32 and v: i32
        println!("Len:{} Cap:{}", map.len(), map.capacity());
    }
}

// map is not an orderd map

// when ever the map is created, by default the len and cap are 0s unless created with some data or with_capacity
// when insert elements --> element is/are stored in bucket(s)
// The latest swiss table implementation, the bucket is 1 control byte and key and values parallel structure
// a bucket is designed to store only one key/value pair
// Number-of-buckets  Usable-Capacity Reserved-HeadRoom Maximum-load-factor
// 0                    0               0                   -
// 4                    3               1                   75%
// 64                  56               8                   87.5%
//
// What is called Table --> Table is nothing but the number of buckets
// Load Factor = Number of elements/Number of buckets -> if it is more than the maximum-load-factor --> The buckets are doubled

// Take a key --> 101 -->SipHash function , 64bit hash key
// 0xAB110034E34334 (assume)
// H1 -> 0XAB110034E343 --> Modulus Algor and get the number of the bucket
// H2 (Finger Print) -> 0X34 (7 bits < 1 byte)
// H2 is stored in control byte (1 byte in the bucket) -> H2 value or EMPTY or DELETED
//
// SIMD can compare  at a time 16 bytes on 86-64 processor, it depends on processor to processor
// Group is nothing but 16 buckets on 86-64 (AMD processors)
