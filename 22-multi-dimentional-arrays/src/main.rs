fn main() {
    let arr2d: [[i32; 2]; 2] = [[10, 20], [30, 40]];
    let arr3d = [[[1, 2], [3, 4], [5, 6]], [[7, 8], [9, 10], [11, 12]]];

    for a1 in arr2d {
        for e in a1 {
            println!("{}", e);
        }
    }

    for a1 in arr3d {
        for a2 in a1 {
            for e in a2 {
                println!("{}", e);
            }
        }
    }

    let slice1 = &arr2d[..];
    println!("{}", std::any::type_name_of_val(slice1));

    let sum = sum_of_2d_slice(&arr2d);
    println!("sum:{}", sum);

    let arr2d: [[i32; 2]; 5] = [[10, 20], [30, 40], [50, 60], [70, 80], [90, 100]];
    let sum = sum_of_2d_slice(&arr2d);
    println!("sum:{}", sum);
}

fn sum_of_2d_slice(s: &[[i32; 2]]) -> i32 {
    let mut sum = 0;

    for a1 in s {
        for e in a1 {
            sum += e;
        }
    }

    return sum;
}
