/// Bob's implementation of mathematical functions
/// This solution will be tested by Alice's test cases

/// Calculate the factorial of a number
/// Returns the factorial of n, or 1 if n is 0
pub fn factorial(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        _ => n * factorial(n - 1),
    }
}

/// Calculate the nth Fibonacci number
/// Returns the nth number in the Fibonacci sequence
pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let mut a = 0;
            let mut b = 1;
            for _ in 2..=n {
                let temp = a + b;
                a = b;
                b = temp;
            }
            b
        }
    }
}

/// Check if a number is prime
/// Returns true if the number is prime, false otherwise
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    
    let sqrt_n = (n as f64).sqrt() as u64;
    for i in (3..=sqrt_n).step_by(2) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

/// Calculate the greatest common divisor of two numbers
/// Returns the GCD of a and b using Euclidean algorithm
pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Calculate the sum of digits in a number
/// Returns the sum of all digits in the given number
pub fn sum_of_digits(mut n: u64) -> u64 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}
