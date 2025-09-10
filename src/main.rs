use rand::{rngs::StdRng, Rng, SeedableRng};
use std::time::Instant;

const N: usize = 1500;

#[inline]
fn idx(i: usize, j: usize, n: usize) -> usize {
    i * n + j
}

fn main() {
    let mut rng = StdRng::seed_from_u64(42);

    let mut a = vec![0.0_f64; N * N];
    let mut b = vec![0.0_f64; N * N];
    let mut c = vec![0.0_f64; N * N];

    for i in 0..N {
        for j in 0..N {
            a[idx(i, j, N)] = rng.random::<f64>();
            b[idx(i, j, N)] = rng.random::<f64>();
        }
    }

    let start = Instant::now();

    for i in 0..N {
        let row_i = i * N;
        for j in 0..N {
            let mut total = 0.0_f64;
            for k in 0..N {
                total += a[row_i + k] * b[k * N + j];
            }
            c[row_i + j] = total;
        }
    }

    let secs = start.elapsed().as_secs_f64();
    println!("{:.6} seconds", secs);
}