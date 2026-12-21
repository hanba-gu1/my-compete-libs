use num_integer::Integer;

pub fn id<T>(x: T) -> T {
    x
}
pub fn composition<S, T, U>(f: impl Fn(T) -> U, g: impl Fn(S) -> T) -> impl Fn(S) -> U {
    move |x| f(g(x))
}

pub fn primes(max: usize) -> Vec<usize> {
    let mut is_prime = vec![true; max];
    is_prime[0..=1].fill(false);
    for i in 2.. {
        if i * i >= max {
            break;
        }
        if is_prime[i] {
            let mut temp = i * 2;
            while temp < max {
                is_prime[temp] = false;
                temp += i;
            }
        }
    }
    is_prime
        .into_iter()
        .enumerate()
        .filter(|&(_, is_prime)| is_prime)
        .map(|(n, _)| n)
        .collect()
}

pub fn binary_search<T, F>(mut ok: T, mut ng: T, mut is_ok: F) -> T
where
    T: Copy + Integer,
    F: FnMut(T) -> bool,
{
    let two = T::one() + T::one();
    loop {
        let (lo, hi) = if ok < ng { (ok, ng) } else { (ng, ok) };
        if hi - lo <= T::one() {
            return ok;
        }
        let mid = lo + (hi - lo) / two;
        if is_ok(mid) {
            ok = mid;
        } else {
            ng = mid;
        }
    }
}
