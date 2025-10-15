use rand::prelude::*;

fn entropy(state: &[bool]) -> usize {
    state.windows(2).filter(|pair| pair[0] != pair[1]).count()
}

fn advance<R: Rng>(state: &mut [bool], rng: &mut R) {
    let i = rng.random_range(0..state.len() - 1);
    state.swap(i, i + 1);
}

fn sim_start(n: usize, window: usize, samples: u64, seed: u64) -> Vec<f64> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut totals = vec![0; window];
    for _sample in 0..samples {
        let mut state: Vec<bool> = (0..2 * n).map(|i| i < n).collect();
        let mut entropies = vec![0; window];
        for i in 0..window {
            entropies[i] = entropy(&state);
            advance(&mut state, &mut rng);
        }
        for i in 0..window {
            totals[i] += entropies[i];
        }
    }
    totals
        .into_iter()
        .map(|t| t as f64 / samples as f64)
        .collect()
}

fn sim_low(n: usize, window: usize, count: usize, samples: u64, seed: u64) -> Vec<f64> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut totals = vec![0; window * 2 + 1];
    let mut success = 0;
    for _sample in 0..samples {
        let mut state: Vec<bool> = vec![false; 2 * n];
        for i in 0..n {
            let position = rng.random_range(0..2 * n - i);
            let mut false_seen = 0;
            for j in 0..state.len() {
                if !state[j] {
                    false_seen += 1;
                }
                if false_seen > position {
                    state[j] = true;
                    break;
                }
            }
        }
        let mut entropies = vec![0; count];
        let mut num_one = 0;
        for i in 0..count {
            entropies[i] = entropy(&state);
            if entropies[i] == 1 && i >= window && i < count - window {
                num_one += 1;
            }
            advance(&mut state, &mut rng);
        }
        if num_one == 0 {
            continue;
        }
        let one_index = rng.random_range(0..num_one);
        let mut ones_seen = 0;
        for i in window..count - window {
            if entropies[i] == 1 {
                ones_seen += 1
            }
            if ones_seen > one_index {
                for j in 0..2 * window + 1 {
                    totals[j] += entropies[i - window + j];
                }
                break;
            }
        }
        success += 1;
    }
    totals
        .into_iter()
        .map(|t| t as f64 / success as f64)
        .collect()
}

fn run_start() {
    let n = 5;
    let window = 100;
    let samples = 100000;
    let seed = 0;
    let result = sim_start(n, window, samples, seed);
    println!(
        "{}",
        result
            .iter()
            .map(|f| format!("{f:.5}"))
            .collect::<Vec<String>>()
            .join(";")
    );
}

fn run_low() {
    let n = 5;
    let window = 100;
    let count = 10_000;
    let samples = 100_000;
    let seed = 0;
    let result = sim_low(n, window, count, samples, seed);
    println!(
        "{}",
        result
            .iter()
            .map(|f| format!("{f:.5}"))
            .collect::<Vec<String>>()
            .join(";")
    );
    println!(
        "{}",
        result
            .iter()
            .rev()
            .map(|f| format!("{f:.5}"))
            .collect::<Vec<String>>()
            .join(";")
    );
}

fn main() {
    let setting = 1;
    match setting {
        0 => run_start(),
        1 => run_low(),
        _ => unimplemented!(),
    }
}
