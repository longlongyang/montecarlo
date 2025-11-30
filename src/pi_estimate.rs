//! # Estimating π using Monte Carlo Method
//!
//! ## How it works
//!
//! Imagine a unit square with a quarter circle inscribed inside it.
//!
//! ```text
//!     1 ┌────────────┐
//!       │░░░░░░░░░   │
//!       │░░░░░░░     │   ░ = Inside circle
//!       │░░░░░       │
//!       │░░░         │   Square area = 1
//!       │░           │   Quarter circle area = π/4
//!     0 └────────────┘
//!       0            1
//! ```
//!
//! If we randomly throw darts at the square:
//! - Points inside circle / Total points ≈ Circle area / Square area = (π/4) / 1 = π/4
//! - Therefore: π ≈ 4 × (Points inside circle / Total points)
//!
//! This is the magic of Monte Carlo: using random experiments to approximate precise mathematical constants!

use rand::Rng;

/// Estimate π using the Monte Carlo method
///
/// # Arguments
/// - `num_samples`: Number of random points to generate. More points = better accuracy.
///
/// # Returns
/// - Estimated value of π
///
/// # Example
/// ```
/// let pi = estimate_pi(1_000_000);
/// println!("Estimated π = {}", pi);
/// ```
pub fn estimate_pi(num_samples: u64) -> f64 {
    let mut rng = rand::thread_rng();
    let mut inside_circle = 0u64;

    for _ in 0..num_samples {
        // Generate a random point in [0, 1) x [0, 1)
        let x: f64 = rng.gen(); // Random number in [0, 1)
        let y: f64 = rng.gen();

        // Check if the point is inside the unit circle (centered at origin, radius 1)
        // Condition: x² + y² ≤ 1
        if x * x + y * y <= 1.0 {
            inside_circle += 1;
        }
    }

    // π ≈ 4 × (points inside circle / total points)
    4.0 * (inside_circle as f64) / (num_samples as f64)
}

/// Run the π estimation demo
pub fn run_demo() {
    println!("📖 [How it works]");
    println!("   Imagine a 1×1 square with a quarter circle (radius=1) inside.");
    println!("   Square area = 1, Quarter circle area = π/4");
    println!("   Randomly throw darts: ratio inside circle ≈ π/4");
    println!("   Therefore: π ≈ 4 × (darts inside / total darts)\n");

    println!("🧪 [Experiment] Observe how estimates improve with more samples:\n");

    let true_pi = std::f64::consts::PI;
    println!("   True value of π = {:.10}\n", true_pi);

    // Different sample sizes
    let sample_sizes = [1_000, 10_000, 100_000, 1_000_000, 10_000_000];

    println!(
        "   {:>12} | {:>14} | {:>12} | {:>10}",
        "Samples", "Estimated π", "Error", "Rel Error"
    );
    println!("   {:-<12}-+-{:-<14}-+-{:-<12}-+-{:-<10}", "", "", "", "");

    for &n in &sample_sizes {
        let estimated_pi = estimate_pi(n);
        let error = (estimated_pi - true_pi).abs();
        let relative_error = error / true_pi * 100.0;

        println!(
            "   {:>12} | {:>14.10} | {:>12.10} | {:>9.6}%",
            format_number(n),
            estimated_pi,
            error,
            relative_error
        );
    }

    println!("\n💡 [Key Observations]");
    println!("   - More samples → estimate closer to true π");
    println!("   - Error decreases at rate O(1/√n) — the Monte Carlo convergence rate");
    println!("   - Even this simple 'dart throwing' method can achieve high precision!");
}

/// Format large numbers with thousand separators
fn format_number(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pi_estimate_reasonable() {
        let pi = estimate_pi(100_000);
        // Estimated π should be in range [3.0, 3.3]
        assert!(
            pi > 3.0 && pi < 3.3,
            "Estimated π = {} is out of reasonable range",
            pi
        );
    }
}
