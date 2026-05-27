/*
By: <Seren Greig>
Date: 2026-05-06
Program Details: <A program to help determine whether or not a person will be on the next ride on the rollercoaster.>
*/

use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("");
    let n: i32 = input.trim().parse().expect("");

    let mut input2 = String::new();
    io::stdin().read_line(&mut input2).expect("");
    let c: i32 = input2.trim().parse().expect("");

    let mut input3 = String::new();
    io::stdin().read_line(&mut input3).expect("");
    let p: i32 = input3.trim().parse().expect("");

    let occupancy = c * p;

    if n <= occupancy{
        println!("Yes");
    } else{
        println!("No");
    }
}
