//! # Random Walk Simulation
//!
//! ## What is a Random Walk?
//!
//! Imagine a drunk person leaving a bar, randomly choosing a direction at each step:
//! - Either move forward one step, or move backward one step
//! - Each direction has 50% probability
//!
//! This is the simplest one-dimensional random walk!
//!
//! ```text
//!    Time →
//!    
//!     +3 │              ╭─╮
//!     +2 │          ╭─╮╯  ╰─╮
//!     +1 │      ╭─╮╯        ╰╮
//!      0 ├──╮  ╯              ╰─
//!     -1 │  ╰─╮
//!     -2 │    ╰╮
//!        └──────────────────────
//! ```
//!
//! Random walks are the foundation for many complex stochastic processes:
//! - Stock price fluctuations
//! - Brownian motion of molecules
//! - The classic "drunkard's walk" problem

use rand::Rng;

/// Simulate a one-dimensional random walk
///
/// # Arguments
/// - `steps`: Number of steps to take
///
/// # Returns
/// - Position at each step (including starting position 0)
pub fn random_walk_1d(steps: usize) -> Vec<i64> {
    let mut rng = rand::thread_rng();
    let mut positions = Vec::with_capacity(steps + 1);
    let mut position: i64 = 0;

    positions.push(position);

    for _ in 0..steps {
        // 50% probability +1, 50% probability -1
        if rng.gen::<bool>() {
            position += 1;
        } else {
            position -= 1;
        }
        positions.push(position);
    }

    positions
}

/// Simulate a two-dimensional random walk
///
/// # Arguments
/// - `steps`: Number of steps to take
///
/// # Returns
/// - Position (x, y) at each step
pub fn random_walk_2d(steps: usize) -> Vec<(i64, i64)> {
    let mut rng = rand::thread_rng();
    let mut positions = Vec::with_capacity(steps + 1);
    let mut x: i64 = 0;
    let mut y: i64 = 0;

    positions.push((x, y));

    for _ in 0..steps {
        // Randomly choose one of four directions
        match rng.gen_range(0..4) {
            0 => x += 1, // Right
            1 => x -= 1, // Left
            2 => y += 1, // Up
            _ => y -= 1, // Down
        }
        positions.push((x, y));
    }

    positions
}

/// Simulate multiple random walk paths and collect endpoint distribution
///
/// # Arguments
/// - `steps`: Number of steps per path
/// - `num_paths`: Number of paths to simulate
///
/// # Returns
/// - List of endpoint positions for all paths
pub fn simulate_endpoints(steps: usize, num_paths: usize) -> Vec<i64> {
    let mut rng = rand::thread_rng();
    let mut endpoints = Vec::with_capacity(num_paths);

    for _ in 0..num_paths {
        let mut position: i64 = 0;
        for _ in 0..steps {
            if rng.gen::<bool>() {
                position += 1;
            } else {
                position -= 1;
            }
        }
        endpoints.push(position);
    }

    endpoints
}

/// Calculate the first passage time to reach a target position
///
/// Example: Starting from 0, how many steps to first reach +5?
pub fn first_passage_time(target: i64, max_steps: usize) -> Option<usize> {
    let mut rng = rand::thread_rng();
    let mut position: i64 = 0;

    for step in 1..=max_steps {
        if rng.gen::<bool>() {
            position += 1;
        } else {
            position -= 1;
        }

        if position == target {
            return Some(step);
        }
    }

    None // Did not reach target within max_steps
}

/// Calculate the return probability for 3D random walk (Polya's theorem)
pub fn return_probability_3d(num_walks: usize, max_steps: usize) -> f64 {
    let mut rng = rand::thread_rng();
    let mut returns = 0;

    for _ in 0..num_walks {
        let mut x: i64 = 0;
        let mut y: i64 = 0;
        let mut z: i64 = 0;

        for _ in 1..=max_steps {
            match rng.gen_range(0..6) {
                0 => x += 1,
                1 => x -= 1,
                2 => y += 1,
                3 => y -= 1,
                4 => z += 1,
                _ => z -= 1,
            }

            if x == 0 && y == 0 && z == 0 {
                returns += 1;
                break;
            }
        }
    }

    returns as f64 / num_walks as f64
}

/// Run the random walk demonstration
pub fn run_demo() {
    println!("📖 [What is a Random Walk?]");
    println!("   Imagine a drunk person starting from a lamppost, randomly choosing");
    println!("   to step forward or backward at each moment.");
    println!("   This『random at every step』motion is called a random walk.");
    println!("   It's the foundation for understanding stock prices, molecular diffusion!\n");

    // ===== Demo 1: Single Path Visualization =====
    println!("═══════════════════════════════════════════════");
    println!("🚶 [Demo 1] 1D Random Walk - Single Path");
    println!("═══════════════════════════════════════════════\n");

    let path = random_walk_1d(50);
    print_1d_path(&path);

    println!(
        "\n   Start: 0, End: {}, Total: {} steps",
        path.last().unwrap(),
        path.len() - 1
    );
    println!(
        "   Maximum: {}, Minimum: {}",
        path.iter().max().unwrap(),
        path.iter().min().unwrap()
    );

    // ===== Demo 2: Endpoint Distribution Statistics =====
    println!("\n═══════════════════════════════════════════════");
    println!("📊 [Demo 2] Endpoint Distribution of 10,000 Paths (100 steps each)");
    println!("═══════════════════════════════════════════════\n");

    let endpoints = simulate_endpoints(100, 10_000);
    print_endpoint_distribution(&endpoints);

    // Statistical information
    let mean: f64 = endpoints.iter().map(|&x| x as f64).sum::<f64>() / endpoints.len() as f64;
    let variance: f64 = endpoints
        .iter()
        .map(|&x| {
            let diff = x as f64 - mean;
            diff * diff
        })
        .sum::<f64>()
        / endpoints.len() as f64;

    println!("\n   📈 Statistics:");
    println!("      Mean endpoint: {:.2} (theoretical: 0)", mean);
    println!(
        "      Variance:      {:.2} (theoretical: steps = 100)",
        variance
    );
    println!(
        "      Std deviation: {:.2} (theoretical: √100 = 10)",
        variance.sqrt()
    );

    // ===== Demo 3: 2D Random Walk =====
    println!("\n═══════════════════════════════════════════════");
    println!("🗺️  [Demo 3] 2D Random Walk - Drunkard on a Plane");
    println!("═══════════════════════════════════════════════\n");

    let path_2d = random_walk_2d(200);
    print_2d_path(&path_2d);

    let (end_x, end_y) = path_2d.last().unwrap();
    let distance = ((*end_x as f64).powi(2) + (*end_y as f64).powi(2)).sqrt();
    println!("\n   Start: (0, 0)");
    println!("   End: ({}, {})", end_x, end_y);
    println!("   Distance from origin: {:.2}", distance);

    // ===== Demo 4: First Passage Time Problem =====
    println!("\n═══════════════════════════════════════════════");
    println!("🎯 [Demo 4] First Passage Time Problem");
    println!("═══════════════════════════════════════════════\n");

    println!("   Question: Starting from 0, how many steps to first reach +10?");
    println!("   Simulating 1000 experiments...\n");

    let mut times: Vec<usize> = Vec::new();

    for _ in 0..1000 {
        if let Some(t) = first_passage_time(10, 10_000) {
            times.push(t);
        }
    }

    if !times.is_empty() {
        let avg_time: f64 = times.iter().sum::<usize>() as f64 / times.len() as f64;
        let min_time = times.iter().min().unwrap();
        let max_time = times.iter().max().unwrap();

        println!("   Successful arrivals: {} / 1000", times.len());
        println!("   Average first passage time: {:.1} steps", avg_time);
        println!(
            "   Fastest: {} steps, Slowest: {} steps",
            min_time, max_time
        );
        println!("   Theoretical (target²): {} steps", 10 * 10);
    }

    // ===== Demo 5: Polya's Theorem (3D Return Probability) =====
    println!("\n═══════════════════════════════════════════════");
    println!("🔮 [Demo 5] Polya's Theorem - 3D Return Probability");
    println!("═══════════════════════════════════════════════\n");

    println!("   In 1D and 2D, a random walker returns to origin with probability 1!");
    println!("   But in 3D, the probability is only about 34%.\n");
    println!("   Simulating 5000 3D random walks (max 10000 steps each)...");

    let return_prob = return_probability_3d(5000, 10_000);
    println!(
        "\n   Simulated return probability: {:.1}%",
        return_prob * 100.0
    );
    println!("   Theoretical value: ~34.05%");

    println!("\n💡 [Fascinating Properties of Random Walks]");
    println!("   1. Expected endpoint is 0 (positive and negative steps cancel)");
    println!("   2. Standard deviation ≈ √steps (diffusion rate)");
    println!("   3. 1D and 2D random walks return to origin with probability 1");
    println!("   4. 3D random walks only have ~34% probability of returning!");
    println!("   5. This explains why you can find your way back in a city (2D)");
    println!("      but get lost in space (3D)!");
}

/// Print a 1D random walk path in the terminal
fn print_1d_path(path: &[i64]) {
    let min_pos = *path.iter().min().unwrap();
    let max_pos = *path.iter().max().unwrap();
    let _height = (max_pos - min_pos + 1) as usize;

    // Limit display height
    let display_min = min_pos.max(-15);
    let display_max = max_pos.min(15);

    // Show only first 60 steps
    let display_steps = path.len().min(60);

    println!("   Position");
    for level in (display_min..=display_max).rev() {
        print!("   {:>3} │", level);
        for i in 0..display_steps {
            if path[i] == level {
                if i == 0 {
                    print!("●"); // Start
                } else if i == display_steps - 1 {
                    print!("◆"); // Current displayed endpoint
                } else {
                    print!("─");
                }
            } else if i > 0
                && ((path[i - 1] < level && path[i] > level)
                    || (path[i - 1] > level && path[i] < level))
            {
                print!("│");
            } else {
                print!(" ");
            }
        }
        println!();
    }
    print!("       └");
    for _ in 0..display_steps {
        print!("─");
    }
    println!("→ Steps");
}

/// Print a histogram of endpoint distribution
fn print_endpoint_distribution(endpoints: &[i64]) {
    use std::collections::HashMap;

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for &e in endpoints {
        // Group into intervals [-30,-25), [-25,-20), ...
        let bucket = (e / 5) * 5;
        *counts.entry(bucket).or_insert(0) += 1;
    }

    let mut buckets: Vec<_> = counts.into_iter().collect();
    buckets.sort_by_key(|(k, _)| *k);

    let max_count = buckets.iter().map(|(_, c)| *c).max().unwrap_or(1);
    let scale = 40.0 / max_count as f64;

    println!("   Endpoint distribution (grouped by intervals):\n");

    for (bucket, count) in &buckets {
        let bar_len = ((*count as f64) * scale) as usize;
        let bar: String = "█".repeat(bar_len);
        println!("   [{:>3},{:>3}) │{} {}", bucket, bucket + 5, bar, count);
    }

    println!("\n   📝 Distribution approximates normal (Central Limit Theorem in action!)");
}

/// Print a 2D random walk path
fn print_2d_path(path: &[(i64, i64)]) {
    // Find boundaries
    let min_x = path.iter().map(|(x, _)| *x).min().unwrap();
    let max_x = path.iter().map(|(x, _)| *x).max().unwrap();
    let min_y = path.iter().map(|(_, y)| *y).min().unwrap();
    let max_y = path.iter().map(|(_, y)| *y).max().unwrap();

    // Limit display range
    let display_min_x = min_x.max(-20);
    let display_max_x = max_x.min(20);
    let display_min_y = min_y.max(-10);
    let display_max_y = max_y.min(10);

    // Create canvas
    let width = (display_max_x - display_min_x + 1) as usize;
    let height = (display_max_y - display_min_y + 1) as usize;
    let mut canvas = vec![vec![' '; width]; height];

    // Mark path points
    for (x, y) in path {
        if *x >= display_min_x && *x <= display_max_x && *y >= display_min_y && *y <= display_max_y
        {
            let col = (*x - display_min_x) as usize;
            let row = (display_max_y - *y) as usize;
            canvas[row][col] = '·';
        }
    }

    // Mark start and end points
    if 0 >= display_min_x && 0 <= display_max_x && 0 >= display_min_y && 0 <= display_max_y {
        let col = (0 - display_min_x) as usize;
        let row = (display_max_y - 0) as usize;
        canvas[row][col] = '●';
    }

    let (end_x, end_y) = path.last().unwrap();
    if *end_x >= display_min_x
        && *end_x <= display_max_x
        && *end_y >= display_min_y
        && *end_y <= display_max_y
    {
        let col = (*end_x - display_min_x) as usize;
        let row = (display_max_y - *end_y) as usize;
        canvas[row][col] = '◆';
    }

    // Print canvas
    println!("   ● = Start (0,0)    ◆ = End    · = Visited points\n");
    for row in &canvas {
        print!("   ");
        for &c in row {
            print!("{}", c);
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_random_walk_length() {
        let path = random_walk_1d(100);
        assert_eq!(path.len(), 101, "Path length should be steps + 1");
        assert_eq!(path[0], 0, "Starting point should be 0");
    }

    #[test]
    fn test_endpoint_distribution_mean_near_zero() {
        let endpoints = simulate_endpoints(1000, 10_000);
        let mean: f64 = endpoints.iter().sum::<i64>() as f64 / endpoints.len() as f64;
        assert!(
            mean.abs() < 5.0,
            "Mean endpoint of many trials should be near 0"
        );
    }

    #[test]
    fn test_2d_walk_starts_at_origin() {
        let path = random_walk_2d(50);
        assert_eq!(path[0], (0, 0), "2D walk should start at origin");
        assert_eq!(path.len(), 51, "Path length should be steps + 1");
    }
}
