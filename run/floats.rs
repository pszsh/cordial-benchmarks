pub fn float(name: &str, calls: usize) -> Option<Vec<u8>> {
    Some(match name {
        "euler14" => natives::euler::as_f64::euler14(calls),
        "euler14_recursive" => natives::euler::as_f64::euler14_recursive(calls),
        "euler3" => natives::euler::as_f64::euler3(calls),
        "euler4" => natives::euler::as_f64::euler4(calls),
        "euler7" => natives::euler::as_f64::euler7(calls),
        "fib" => natives::euler::as_f64::fib(calls),
        "palindrome_arith" => natives::euler::as_f64::palindrome_arith(calls),
        "primes" => natives::euler::as_f64::primes(calls),
        _ => return None,
    })
}
