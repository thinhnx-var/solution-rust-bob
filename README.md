# Rust Math Functions Solution

Bob's implementation of various mathematical functions in Rust.

## Functions Implemented

- `factorial(n)` - Calculate factorial of a number
- `fibonacci(n)` - Calculate nth Fibonacci number  
- `is_prime(n)` - Check if a number is prime
- `gcd(a, b)` - Calculate greatest common divisor
- `sum_of_digits(n)` - Calculate sum of digits in a number

## Build and Test

```bash
cargo build
cargo test
```

## Usage

```rust
use math_functions::*;

let fact = factorial(5); // 120
let fib = fibonacci(10); // 55
let prime = is_prime(17); // true
let gcd_result = gcd(48, 18); // 6
let digit_sum = sum_of_digits(123); // 6
```
