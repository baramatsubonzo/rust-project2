use rand::{rngs::StdRng, Rng, SeedableRng};
use std::time::Instant;
use std::thread;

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
    // Transpose matrix B to improve memory locality in multiplication
    let mut bt = vec![0.0_f64; N*N];
    for i in 0..N {
        let row = i * N;
        for j in 0..N {
            bt[j * N + i] = b[row + j]; // bt[j][i] = b[i][j]
        }
    }

    let start = Instant::now();
    // Check the available parallelism
    let n_threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let rows_per_chunk = (N + n_threads - 1) / n_threads;
    let elems_per_chunk = rows_per_chunk * N;

    thread::scope(|scope| {
        for (chunk_idx, c_chunk) in c.chunks_mut(elems_per_chunk).enumerate() {
            let i_start = chunk_idx * rows_per_chunk;

            let a_ref = &a;
            let bt_ref = &bt;

            scope.spawn(move || {
                for (local_i, crow) in c_chunk.chunks_mut(N).enumerate() {
                    let i = i_start + local_i;
                    if i >= N {break;}

                    let arow = &a_ref[i * N .. (i + 1) * N];
                    for j in 0..N {
                        let btrow = &bt_ref[j * N .. (j + 1) * N];
                        let mut total = 0.0_f64;
                        for k in 0..N {
                            total += arow[k] * btrow[k];
                        }
                        crow[j] = total;
                    }
                }
            });
        }
    });

    let secs = start.elapsed().as_secs_f64();
    println!("{:.6} seconds (std threads + B^T, {} threads)", secs, n_threads);
}