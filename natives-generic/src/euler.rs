use std::hint::black_box;

use crate::number::Whole;

fn fib_of<N: Whole>(n: N) -> N {
    if n < N::of(2) {
        return n;
    }
    fib_of(n - N::of(1)) + fib_of(n - N::of(2))
}

fn is_prime<N: Whole>(n: N) -> N {
    if n < N::of(2) {
        return N::of(0);
    }
    let mut d = N::of(2);
    while d * d <= n {
        if n % d == N::of(0) {
            return N::of(0);
        }
        d += N::of(1);
    }
    N::of(1)
}

fn count_primes<N: Whole>(limit: N) -> N {
    let mut count = N::of(0);
    let mut i = N::of(0);
    while i < limit {
        count += is_prime(i);
        i += N::of(1);
    }
    count
}

fn largest_prime_factor<N: Whole>(n: N) -> N {
    let mut x = n;
    let mut f = N::of(2);
    let mut best = N::of(1);
    while f * f <= x {
        while x % f == N::of(0) {
            best = f;
            x = x / f;
        }
        f += N::of(1);
    }
    if x > N::of(1) {
        best = x;
    }
    best
}

fn reverse_num<N: Whole>(n: N) -> N {
    let mut r = N::of(0);
    let mut x = n;
    while x > N::of(0) {
        r = r * N::of(10) + (x % N::of(10));
        x = x / N::of(10);
    }
    r
}

fn largest_palindrome<N: Whole>() -> N {
    let mut best = N::of(0);
    let mut i = black_box(N::of(100));
    while i < N::of(1000) {
        let mut j = i;
        while j < N::of(1000) {
            let p = i * j;
            if p > best && p == reverse_num(p) {
                best = p;
            }
            j += N::of(1);
        }
        i += N::of(1);
    }
    best
}

fn largest_hex_palindrome<N: Whole>() -> N {
    let mut best = N::of(0);
    let mut i = black_box(N::of(100));
    while i < N::of(1000) {
        let mut j = i;
        while j < N::of(1000) {
            let p = i * j;
            if p > best {
                let s = format!("{:x}", p.whole());
                let r: String = s.chars().rev().collect();
                if s == r {
                    best = p;
                }
            }
            j += N::of(1);
        }
        i += N::of(1);
    }
    best
}

fn nth_prime<N: Whole>(k: N) -> N {
    let mut count = N::of(0);
    let mut n = N::of(1);
    while count < k {
        n += N::of(1);
        if is_prime(n) == N::of(1) {
            count += N::of(1);
        }
    }
    n
}

fn collatz_len<N: Whole>(n: N) -> N {
    let mut x = n;
    let mut c = N::of(1);
    while x > N::of(1) {
        if x % N::of(2) == N::of(0) {
            x = x / N::of(2);
        } else {
            x = N::of(3) * x + N::of(1);
        }
        c += N::of(1);
    }
    c
}

fn longest_collatz<N: Whole>(limit: N) -> N {
    let mut best = N::of(0);
    let mut best_n = N::of(0);
    let mut i = N::of(1);
    while i < limit {
        let c = collatz_len(i);
        if c > best {
            best = c;
            best_n = i;
        }
        i += N::of(1);
    }
    best_n
}

fn collatz_len_recursive<N: Whole>(x: N) -> N {
    if x <= N::of(1) {
        return N::of(1);
    }
    if x % N::of(2) == N::of(0) {
        return N::of(1) + collatz_len_recursive(x / N::of(2));
    }
    N::of(1) + collatz_len_recursive(N::of(3) * x + N::of(1))
}

fn longest_collatz_recursive<N: Whole>(limit: N) -> N {
    let mut best = N::of(0);
    let mut best_n = N::of(0);
    let mut i = N::of(1);
    while i < limit {
        let c = collatz_len_recursive(i);
        if c > best {
            best = c;
            best_n = i;
        }
        i += N::of(1);
    }
    best_n
}

fn text<N: Whole>(value: N) -> Vec<u8> {
    value.whole().to_string().into_bytes()
}

pub fn fib(_: usize) -> Vec<u8> {
    text(fib_of::<i64>(black_box(30)))
}

pub fn primes(_: usize) -> Vec<u8> {
    text(count_primes::<i64>(black_box(50000)))
}

pub fn euler3(_: usize) -> Vec<u8> {
    text(largest_prime_factor::<i64>(black_box(600851475143)))
}

pub fn palindrome_arith(_: usize) -> Vec<u8> {
    text(largest_palindrome::<i64>())
}

pub fn euler4(_: usize) -> Vec<u8> {
    text(largest_hex_palindrome::<i64>())
}

pub fn euler7(_: usize) -> Vec<u8> {
    text(nth_prime::<i64>(black_box(10001)))
}

pub fn euler14(_: usize) -> Vec<u8> {
    text(longest_collatz::<i64>(black_box(100000)))
}

pub fn euler14_recursive(_: usize) -> Vec<u8> {
    text(longest_collatz_recursive::<i64>(black_box(100000)))
}
