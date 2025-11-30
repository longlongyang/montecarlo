//! # Monte Carlo Integration
//!
//! ## How it works
//!
//! The definite integral ∫[a,b] f(x) dx represents the area under the curve f(x).
//!
//! The Monte Carlo approach:
//! 1. Randomly sample N points x₁, x₂, ..., xₙ from interval [a, b]
//! 2. Compute the average of function values: avg = (f(x₁) + f(x₂) + ... + f(xₙ)) / N
//! 3. Integral ≈ (b - a) × avg
//!
//! Why does this work?
//! - Integral = interval length × average function value
//! - Random sampling average converges to true average with enough samples
//!
//! ```text
//!     f(x)
//!       │    ╭──╮
//!       │   ╱    ╲
//!       │  ╱      ╲      Sample N random points
//!       │ •  •  •  • •   Compute average f(x)
//!       │╱          ╲    Multiply by interval length
//!     ──┼────────────────► x
//!       a            b
//! ```

use rand::Rng;

/// Estimate definite integral ∫[a,b] f(x) dx using Monte Carlo method
///
/// # Arguments
/// - `f`: The function to integrate
/// - `a`: Lower bound of integration
/// - `b`: Upper bound of integration
/// - `num_samples`: Number of random sample points
///
/// # Returns
/// - Estimated integral value
#[allow(dead_code)]
pub fn monte_carlo_integrate<F>(f: F, a: f64, b: f64, num_samples: u64) -> f64
where
    F: Fn(f64) -> f64,
{
    let mut rng = rand::thread_rng();
    let mut sum = 0.0;

    for _ in 0..num_samples {
        // Uniformly sample from [a, b]
        let x = a + (b - a) * rng.gen::<f64>();
        sum += f(x);
    }

    // Integral ≈ interval length × average function value
    (b - a) * sum / (num_samples as f64)
}

/// Estimate integral with standard error (helps understand reliability)
pub fn monte_carlo_integrate_with_error<F>(f: F, a: f64, b: f64, num_samples: u64) -> (f64, f64)
where
    F: Fn(f64) -> f64,
{
    let mut rng = rand::thread_rng();
    let mut sum = 0.0;
    let mut sum_sq = 0.0; // For variance calculation

    for _ in 0..num_samples {
        let x = a + (b - a) * rng.gen::<f64>();
        let fx = f(x);
        sum += fx;
        sum_sq += fx * fx;
    }

    let n = num_samples as f64;
    let mean = sum / n;
    let integral = (b - a) * mean;

    // Sample variance
    let variance = (sum_sq / n - mean * mean) * (b - a) * (b - a);
    // Standard error = std dev / √n
    let std_error = (variance / n).sqrt();

    (integral, std_error)
}

/// Run the integration demo
pub fn run_demo() {
    println!("📖 [How it works]");
    println!("   Integral = interval length × average function value over the interval");
    println!("   We randomly sample many points in [a, b], compute average f(x),");
    println!("   then multiply by interval length to get the integral!\n");

    // ===== Example 1: ∫[0,1] x² dx =====
    println!("═══════════════════════════════════════════════");
    println!("🔢 [Example 1] Computing ∫₀¹ x² dx");
    println!("═══════════════════════════════════════════════\n");

    let true_value_1 = 1.0 / 3.0; // ∫x² dx = x³/3, from 0 to 1 = 1/3
    println!(
        "   Analytical solution (true value) = 1/3 ≈ {:.10}\n",
        true_value_1
    );

    demo_integral(|x| x * x, 0.0, 1.0, true_value_1, "x²");

    // ===== Example 2: ∫[0,π] sin(x) dx =====
    println!("\n═══════════════════════════════════════════════");
    println!("🔢 [Example 2] Computing ∫₀^π sin(x) dx");
    println!("═══════════════════════════════════════════════\n");

    let true_value_2 = 2.0; // ∫sin(x) dx = -cos(x), from 0 to π = 2
    println!("   Analytical solution (true value) = 2.0\n");

    demo_integral(f64::sin, 0.0, std::f64::consts::PI, true_value_2, "sin(x)");

    // ===== Example 3: Gaussian integral (no closed form!) =====
    println!("\n═══════════════════════════════════════════════");
    println!("🔢 [Example 3] Computing ∫₀¹ e^(-x²) dx (Gaussian integral)");
    println!("═══════════════════════════════════════════════\n");

    // This integral has no elementary closed form!
    // True value ≈ 0.7468241328... (related to error function erf)
    let true_value_3 = 0.7468241328124271;
    println!("   This integral has NO closed-form solution!");
    println!("   Reference value ≈ {:.10}\n", true_value_3);
    println!("   💡 This is where Monte Carlo shines: even without a formula, we can estimate!\n");

    demo_integral(|x| (-x * x).exp(), 0.0, 1.0, true_value_3, "e^(-x²)");

    // ===== Example 4: Quarter circle area =====
    println!("\n═══════════════════════════════════════════════");
    println!("🔢 [Example 4] Computing ∫₀¹ √(1-x²) dx (Quarter circle area)");
    println!("═══════════════════════════════════════════════\n");

    let true_value_4 = std::f64::consts::PI / 4.0;
    println!("   Analytical solution = π/4 ≈ {:.10}\n", true_value_4);
    println!("   💡 This is another way to estimate π!\n");

    demo_integral(|x| (1.0 - x * x).sqrt(), 0.0, 1.0, true_value_4, "√(1-x²)");

    // ===== Example 5: Oscillating function =====
    println!("\n═══════════════════════════════════════════════");
    println!("🔢 [Example 5] Computing ∫₀^2π sin²(x) dx");
    println!("═══════════════════════════════════════════════\n");

    let true_value_5 = std::f64::consts::PI; // ∫sin²(x)dx over [0,2π] = π
    println!("   Analytical solution = π ≈ {:.10}\n", true_value_5);

    demo_integral(
        |x| x.sin().powi(2),
        0.0,
        2.0 * std::f64::consts::PI,
        true_value_5,
        "sin²(x)",
    );

    println!("\n💡 [Key Takeaways]");
    println!("   - Monte Carlo integration works for ANY function, no antiderivative needed");
    println!("   - Error decreases as O(1/√n) — need 4x samples to halve error");
    println!("   - For high-dimensional integrals (10+ dims), MC beats traditional methods!");
}

/// Demo a specific integral
fn demo_integral<F>(f: F, a: f64, b: f64, true_value: f64, func_name: &str)
where
    F: Fn(f64) -> f64 + Copy,
{
    let sample_sizes = [1_000, 10_000, 100_000, 1_000_000];

    println!(
        "   {:>10} | {:>14} | {:>12} | {:>12}",
        "Samples", "Estimate", "Error", "Std Error"
    );
    println!("   {:-<10}-+-{:-<14}-+-{:-<12}-+-{:-<12}", "", "", "", "");

    for &n in &sample_sizes {
        let (estimate, std_error) = monte_carlo_integrate_with_error(f, a, b, n);
        let error = (estimate - true_value).abs();

        println!(
            "   {:>10} | {:>14.10} | {:>12.10} | {:>12.10}",
            format_number(n),
            estimate,
            error,
            std_error
        );
    }

    println!(
        "\n   ✨ Integration of f(x) = {} over [{}, {:.4}] complete",
        func_name, a, b
    );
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
    fn test_integrate_x_squared() {
        let result = monte_carlo_integrate(|x| x * x, 0.0, 1.0, 100_000);
        let true_value = 1.0 / 3.0;
        assert!(
            (result - true_value).abs() < 0.01,
            "∫x² dx estimate {} differs too much from true value {}",
            result,
            true_value
        );
    }
}
