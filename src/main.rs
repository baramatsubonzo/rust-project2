use rand::{rngs::StdRng, Rng, SeedableRng};
use rayon::prelude::*;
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

    let mut bt = vec![0.0_f64; N*N];
    for i in 0..N {
        let row = i * N;
        for j in 0..N {
            bt[j * N + i] = b[row + j]; // bt[j][i] = b[i][j]
        }
    }

    let start = Instant::now();

    c.par_chunks_mut(N)
        .enumerate()
        .for_each(|(i, crow)| {
            let arow = &a[i * N .. (i + 1) * N];
            for j in 0..N {
                let btrow = &bt[j * N .. (j+1)*N];
                let mut total = 0.0_f64;
                for k in 0..N {
                    total += arow[k] * btrow[k];
                }
                crow[j] = total;
            }
        });

    let secs = start.elapsed().as_secs_f64();
    println!("{:.6} seconds", secs);
}