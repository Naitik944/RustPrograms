// Function to read input and populate the array
fn input(a: &mut [i32], n: usize) {
    println!("Enter {} numbers:\n", n);
    for i in 0..n {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let num: i32 = input.trim().parse().expect("Invalid number");
        a[i] = num;
    }
}

// Function to calculate the sum of all elements in the array
fn process_sum(a: &[i32]) -> i32 {
    let sum: i32 = a.iter().sum();
    sum
}

// Function to display the final sum
fn output_sum(total_sum: i32) {
    println!("\nTotal Sum of numbers is: {}", total_sum);
}

fn main() {
    // Read the number of elements
    let n: usize = read_line_usize().expect("Invalid input");

    let mut array: [i32; n] = unsafe { std::mem::zeroed().to_mut() };
    input(&mut array, n);

    let total = process_sum(&array);
    output_sum(total);
}

// Helper to read integer input from stdin
fn read_line_usize() -> usize {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let n: usize = input.trim().parse().expect("Invalid number");
    n
}
