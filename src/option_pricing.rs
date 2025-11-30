//! # Option Pricing & Gambler's Ruin Problem
//!
//! This module contains two interesting Monte Carlo applications:
//! 1. European call option pricing using Monte Carlo
//! 2. Classic Gambler's Ruin problem simulation

use rand::Rng;
use rand_distr::{Distribution, Normal};

// ============================================================================
//                        Part 1: European Call Option Pricing
// ============================================================================

/// Price a European call option using Monte Carlo simulation
///
/// ## What is an Option?
/// Imagine you're bullish on a stock but worried it might drop. An option is like "insurance":
/// - You pay a small premium to buy a right (not obligation)
/// - This right lets you buy the stock at a fixed price in the future
/// - If stock goes up, you profit; if it drops, you only lose the premium
///
/// ## Monte Carlo Pricing Approach
/// 1. Simulate stock price movement (assuming Geometric Brownian Motion)
/// 2. Generate thousands of possible price paths
/// 3. Calculate payoff at expiration for each path
/// 4. Average the payoffs and discount to present value
///
/// # Arguments
/// - `s0`: Current stock price
/// - `k`: Strike price
/// - `r`: Risk-free interest rate (annualized)
/// - `sigma`: Volatility (annualized)
/// - `t`: Time to expiration (in years)
/// - `num_samples`: Number of simulation paths
///
/// # Returns
/// - Estimated option price
pub fn monte_carlo_european_call(
    s0: f64,
    k: f64,
    r: f64,
    sigma: f64,
    t: f64,
    num_samples: u64,
) -> f64 {
    let mut rng = rand::thread_rng();

    // Create standard normal distribution
    let normal = Normal::new(0.0, 1.0).unwrap();

    let mut payoff_sum = 0.0;

    for _ in 0..num_samples {
        // Generate standard normal random number
        let z: f64 = normal.sample(&mut rng);

        // Calculate terminal stock price using Geometric Brownian Motion
        // S_T = S_0 * exp((r - σ²/2)*T + σ*√T*Z)
        // Using risk-free rate r (risk-neutral pricing)
        let drift = (r - 0.5 * sigma * sigma) * t;
        let diffusion = sigma * t.sqrt() * z;
        let s_t = s0 * (drift + diffusion).exp();

        // Call option payoff: max(S_T - K, 0)
        let payoff = (s_t - k).max(0.0);
        payoff_sum += payoff;
    }

    // Discount average payoff to present value
    let avg_payoff = payoff_sum / (num_samples as f64);
    let discount_factor = (-r * t).exp();

    avg_payoff * discount_factor
}

/// European put option pricing
#[allow(dead_code)]
pub fn monte_carlo_european_put(
    s0: f64,
    k: f64,
    r: f64,
    sigma: f64,
    t: f64,
    num_samples: u64,
) -> f64 {
    let mut rng = rand::thread_rng();
    let normal = Normal::new(0.0, 1.0).unwrap();

    let mut payoff_sum = 0.0;

    for _ in 0..num_samples {
        let z: f64 = normal.sample(&mut rng);
        let drift = (r - 0.5 * sigma * sigma) * t;
        let diffusion = sigma * t.sqrt() * z;
        let s_t = s0 * (drift + diffusion).exp();

        // Put option payoff: max(K - S_T, 0)
        let payoff = (k - s_t).max(0.0);
        payoff_sum += payoff;
    }

    let avg_payoff = payoff_sum / (num_samples as f64);
    let discount_factor = (-r * t).exp();

    avg_payoff * discount_factor
}

/// Black-Scholes formula for European call option (reference value)
pub fn black_scholes_call(s0: f64, k: f64, r: f64, sigma: f64, t: f64) -> f64 {
    let d1 = ((s0 / k).ln() + (r + 0.5 * sigma * sigma) * t) / (sigma * t.sqrt());
    let d2 = d1 - sigma * t.sqrt();

    s0 * standard_normal_cdf(d1) - k * (-r * t).exp() * standard_normal_cdf(d2)
}

/// Standard normal cumulative distribution function (approximation)
fn standard_normal_cdf(x: f64) -> f64 {
    0.5 * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

/// Error function approximation
fn erf(x: f64) -> f64 {
    // Abramowitz and Stegun approximation
    let a1 = 0.254829592;
    let a2 = -0.284496736;
    let a3 = 1.421413741;
    let a4 = -1.453152027;
    let a5 = 1.061405429;
    let p = 0.3275911;

    let sign = if x >= 0.0 { 1.0 } else { -1.0 };
    let x = x.abs();

    let t = 1.0 / (1.0 + p * x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x).exp();

    sign * y
}

// ============================================================================
//                        Part 2: Gambler's Ruin Problem
// ============================================================================

/// Simulate the Gambler's Ruin problem
///
/// ## Problem Description
/// A gambler enters a casino with `initial_money` dollars, aiming to reach `target_money`.
/// Each round:
/// - Win $1 with probability `win_prob`
/// - Lose $1 with probability `1 - win_prob`
///
/// Question: What's the probability of going bankrupt?
///
/// ## Monte Carlo Approach
/// Instead of deriving formulas, we actually "play" tens of thousands of games
/// and count how many times the gambler goes broke.
///
/// # Returns
/// - (bankruptcy_probability, average_games_played, success_probability)
pub fn simulate_gamblers_ruin(
    initial_money: i64,
    target_money: i64,
    win_prob: f64,
    num_simulations: u64,
) -> (f64, f64, f64) {
    let mut rng = rand::thread_rng();
    let mut bankruptcies = 0u64;
    let mut total_games = 0u64;

    for _ in 0..num_simulations {
        let mut money = initial_money;
        let mut games = 0u64;

        // Play until bankrupt or reach target
        while money > 0 && money < target_money {
            games += 1;
            if rng.gen::<f64>() < win_prob {
                money += 1; // Win
            } else {
                money -= 1; // Lose
            }
        }

        if money == 0 {
            bankruptcies += 1;
        }
        total_games += games;
    }

    let bankruptcy_prob = (bankruptcies as f64) / (num_simulations as f64);
    let avg_games = (total_games as f64) / (num_simulations as f64);
    let win_prob_result = 1.0 - bankruptcy_prob;

    (bankruptcy_prob, avg_games, win_prob_result)
}

/// Theoretical solution for Gambler's Ruin (for verification)
pub fn theoretical_ruin_probability(initial: i64, target: i64, p: f64) -> f64 {
    if (p - 0.5).abs() < 1e-10 {
        // Special case: p = 0.5
        1.0 - (initial as f64) / (target as f64)
    } else {
        let q = 1.0 - p;
        let r = q / p;
        (r.powi(target as i32) - r.powi(initial as i32)) / (r.powi(target as i32) - 1.0)
    }
}

// ============================================================================
//                              Demo Functions
// ============================================================================

/// Run option pricing and gambler's ruin demos
pub fn run_demo() {
    run_option_demo();
    println!("\n");
    run_gambling_demo();
}

/// Option pricing demo
fn run_option_demo() {
    println!("═══════════════════════════════════════════════");
    println!("💹 [European Call Option Pricing]");
    println!("═══════════════════════════════════════════════\n");

    println!("📖 [What is an Option?]");
    println!("   Suppose you're bullish on Apple stock, currently at $100.");
    println!("   You buy a 'call option' to purchase at $105 in 1 year.");
    println!("   - If stock rises to $120: profit = $120 - $105 = $15 🎉");
    println!("   - If stock drops to $90: don't exercise, lose only the premium\n");

    println!("📖 [Monte Carlo Pricing Approach]");
    println!("   Stock prices move randomly like a 'drunkard's walk' (Geometric Brownian Motion).");
    println!("   We simulate thousands of possible price paths, compute average payoff,");
    println!("   then discount to present value — that's the option's fair price!\n");

    // Parameters
    let s0 = 100.0; // Current stock price
    let k = 105.0; // Strike price
    let r = 0.05; // Risk-free rate 5%
    let sigma = 0.2; // Volatility 20%
    let t = 1.0; // 1 year to expiration

    println!("🔧 [Parameters]");
    println!("   Current stock price S₀ = ${:.2}", s0);
    println!("   Strike price K = ${:.2}", k);
    println!("   Risk-free rate r = {:.1}%", r * 100.0);
    println!("   Volatility σ = {:.1}%", sigma * 100.0);
    println!("   Time to expiration T = {:.1} year\n", t);

    // Black-Scholes theoretical price
    let bs_price = black_scholes_call(s0, k, r, sigma, t);
    println!("📐 Black-Scholes theoretical price = ${:.4}\n", bs_price);

    println!("🎲 [Monte Carlo Simulation Results]\n");
    println!(
        "   {:>12} | {:>14} | {:>12}",
        "Simulations", "Option Price", "BS Error"
    );
    println!("   {:-<12}-+-{:-<14}-+-{:-<12}", "", "", "");

    let sample_sizes = [1_000, 10_000, 100_000, 1_000_000];

    for &n in &sample_sizes {
        let mc_price = monte_carlo_european_call(s0, k, r, sigma, t, n);
        let error = (mc_price - bs_price).abs();
        println!(
            "   {:>12} | ${:>13.4} | ${:>11.4}",
            format_number(n),
            mc_price,
            error
        );
    }

    println!("\n💡 [Observation]");
    println!("   Monte Carlo price converges to Black-Scholes as simulations increase!");
    println!("   This validates our random simulation approach.");
}

/// Gambler's Ruin demo
fn run_gambling_demo() {
    println!("═══════════════════════════════════════════════");
    println!("🎰 [Gambler's Ruin Problem]");
    println!("═══════════════════════════════════════════════\n");

    println!("📖 [Problem Description]");
    println!("   A gambler enters a casino with $10, aiming to reach $20.");
    println!("   Each round: win $1 with probability p, lose $1 with probability (1-p).");
    println!("   Game continues until bankrupt ($0) or reach goal ($20).");
    println!("   Question: What's the probability of going bankrupt?\n");

    println!("🎲 [Monte Carlo Simulation] Running 100,000 gambling sessions\n");

    let initial = 10;
    let target = 20;
    let num_sims = 100_000;

    println!(
        "   {:>10} | {:>12} | {:>12} | {:>12} | {:>10}",
        "Win Prob", "Ruin Prob", "Theoretical", "Success Rate", "Avg Games"
    );
    println!(
        "   {:-<10}-+-{:-<12}-+-{:-<12}-+-{:-<12}-+-{:-<10}",
        "", "", "", "", ""
    );

    let win_probs = [0.4, 0.45, 0.5, 0.55, 0.6];

    for &p in &win_probs {
        let (ruin_prob, avg_games, success_prob) =
            simulate_gamblers_ruin(initial, target, p, num_sims);
        let theoretical = theoretical_ruin_probability(initial, target, p);

        println!(
            "   {:>10.0}% | {:>11.2}% | {:>11.2}% | {:>11.2}% | {:>10.1}",
            p * 100.0,
            ruin_prob * 100.0,
            theoretical * 100.0,
            success_prob * 100.0,
            avg_games
        );
    }

    println!("\n💡 [Key Insights]");
    println!("   - Even with 50% win rate (fair game), success rate is only ~50%!");
    println!("   - Below 50% win rate, bankruptcy probability skyrockets");
    println!("   - This is why 'the house always wins' — casinos need only a tiny edge");
    println!("   - Monte Carlo lets us find answers without complex math derivations!");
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
    fn test_option_price_positive() {
        let price = monte_carlo_european_call(100.0, 105.0, 0.05, 0.2, 1.0, 10_000);
        assert!(price > 0.0, "期权价格应该为正");
        assert!(price < 100.0, "期权价格应该小于股价");
    }

    #[test]
    fn test_gamblers_ruin_fair_game() {
        let (ruin_prob, _, _) = simulate_gamblers_ruin(10, 20, 0.5, 10_000);
        // 公平游戏中，从 10 到 20，理论破产概率应该是 50%
        assert!(
            (ruin_prob - 0.5).abs() < 0.05,
            "公平游戏破产概率应接近 50%，实际为 {:.2}%",
            ruin_prob * 100.0
        );
    }
}
