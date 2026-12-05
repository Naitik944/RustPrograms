use std::io::{self, Write};

fn input(a: &mut [i32]) -> io::Result<()> {
    println!("Enter {} numbers:", a.len());
    for number in a {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        *number = line
            .trim()
            .parse()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid number"))?;
    }
    Ok(())
}

fn process_sum(a: &[i32]) -> i64 {
    a.iter().map(|&number| i64::from(number)).sum()
}

fn output_sum(total_sum: i64) {
    println!("Total Sum of numbers is: {}", total_sum);
}

fn read_line_usize() -> io::Result<usize> {
    print!("Enter the number of values: ");
    io::stdout().flush()?;

    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    line.trim()
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid number"))
}

fn main() -> io::Result<()> {
    let n = read_line_usize()?;
    let mut array = vec![0i32; n];
    input(&mut array)?;

    output_sum(process_sum(&array));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_numbers() {
        assert_eq!(process_sum(&[1, 2, 3]), 6);
        assert_eq!(process_sum(&[-4, 4, 10]), 10);
    }

    #[test]
    fn handles_empty_slice() {
        assert_eq!(process_sum(&[]), 0);
    }

    #[test]
    fn sum_uses_wide_type_for_i32_values() {
        assert_eq!(
            process_sum(&[i32::MAX, i32::MAX]),
            i64::from(i32::MAX) * 2
        );
    }
}
