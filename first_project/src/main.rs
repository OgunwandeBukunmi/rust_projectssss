//TIPS FOR RUST 
//PRINT VARIABLES ARE "println!()"
//IF YOU WANT TO PRINT A VARIABLE IT GOES LIKE THIS "println!("{}", variable name)"
//HOW TO PRINT OUT AN ARRAY "println!("Text and shiiiii : {:?}", Array)"

// fn main() {
//     println!("Hello, Rust from Cargo!");
// }


//primitive data types
//int, float, bool, char

//Integer
// there are signed and unsigned integers 
// integers that can be signed start fro,
// i8 , i16 , i32, i64, i128
//unsigned 
//u8, u16, u32,u64,u128
// and they both have min and max values of -2^value to +2^value for unsigned and for signed -2^value-1 and 2^value-1

fn main(){
    let x:u8 = 140;
    println!("This is an unsigned integer: {}", x);




//floating points
//there are two types  f32 and f64
let pi:f64 = 3.68;
println!("{}",pi);


//Coumpound Data Types
//arrays, tuples, slices, and strings


//Arrays 
//let Array = [type of each element, number of elements in the array = [Array Elements]
let numbers : [i32; 5] = [1,2,3,4,5]; //must be homogenous and have the same time of elements and 

println!("Array numbers: {:?}", numbers );

//Tuple
let human = ("Alice", 30, false);// they can have elements of differnet types because they are added to the heap memory


//Slice
//slices are just like a refrence to a slice of an actual value already in memory 
// it contains the address of the actual value and the length that it is going to slice out

let arandom_array: [u32; 4] = [12,234,34,23];

let arrayslice: &[u32] = &arandom_array [1..4];
println!("This is a random array slice, {:?}" , arrayslice);

//string
let first_string: String = String::from("Hell,");

let helpmefrom_rust: &str = "Help me from rust";

println!("This user says, {}" , helpmefrom_rust);

let mut arandomnumber: i8 = 5;
arandomnumber = 6;

println!("This is a random number btw lets see if i can change the value: {}", arandomnumber);

//right now i know about data types like integres, float and boolean
//compound data types like array, tuples, and string, struct and impl,
//i also know about functions and block statements and expression
//if conditions, loops , for loop, while loop, 
//refrences, mutability, ownership




}