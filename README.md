# 🎲 Monte Carlo Methods in Rust

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

A fun, interactive Rust project for learning **Monte Carlo methods** through practical examples. Perfect for students, developers, and anyone curious about probabilistic algorithms!

## ✨ What is Monte Carlo?

Monte Carlo methods use **random sampling** to solve problems that might be deterministic in principle. Instead of solving complex equations, we simulate millions of random experiments and observe the results.

> *"Roll the dice a million times, and you'll discover the secrets of the universe."*

## 🎯 Features

This project includes **4 interactive examples**:

| Example | Description | Key Concepts |
|---------|-------------|--------------|
| 🥧 **Pi Estimation** | Estimate π by throwing random darts | Basic MC sampling, convergence |
| 📐 **Integration** | Compute definite integrals | MC integration, variance reduction |
| 💰 **Option Pricing** | Price European call options | Black-Scholes, risk-neutral pricing |
| 🎰 **Gambler's Ruin** | Simulate bankruptcy probability | Markov chains, random walks |
| 🚶 **Random Walk** | Visualize 1D/2D random walks | Brownian motion, diffusion |

## 🚀 Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.70 or later

### Installation

```bash
git clone https://github.com/yourusername/monte_carlo_fun.git
cd monte_carlo_fun
cargo run --release
```

### Usage

Run the program and select an example from the interactive menu:

```
🎲 ========================================== 🎲
   Welcome to Monte Carlo Methods Explorer!
🎲 ========================================== 🎲

╔══════════════════════════════════════════════╗
║           🎯 Select an Example               ║
╠══════════════════════════════════════════════╣
║  1. 🥧 Estimate π (Classic Introduction)     ║
║  2. 📐 Monte Carlo Integration               ║
║  3. 💰 Option Pricing & Gambler's Ruin       ║
║  4. 🚶 Random Walk Simulation                ║
║  5. 🚪 Exit                                  ║
╚══════════════════════════════════════════════╝
```

## 📚 Examples Explained

### 1. 🥧 Estimating π

The classic Monte Carlo example! We throw random darts at a unit square and count how many land inside a quarter circle.

```
    1 ┌────────────┐
      │░░░░░░░░░   │
      │░░░░░░░     │   ░ = Inside circle
      │░░░░░       │
      │░░░         │   Square area = 1
      │░           │   Quarter circle area = π/4
    0 └────────────┘
      0            1
```

**Why it works:** The ratio of points inside the circle to total points ≈ π/4

**Sample output:**
```
     Samples |     Estimated π |        Error |    Rel Error
-------------+-----------------+--------------+-------------
       1,000 |    3.1480000000 | 0.0064073464 |   0.203943%
      10,000 |    3.1432000000 | 0.0016073464 |   0.051161%
     100,000 |    3.1410400000 | 0.0005526536 |   0.017591%
   1,000,000 |    3.1418080000 | 0.0002153464 |   0.006854%
```

### 2. 📐 Monte Carlo Integration

Compute integrals by random sampling - no need to find antiderivatives!

**Supported functions:**
- `∫₀¹ x² dx = 1/3`
- `∫₀^π sin(x) dx = 2`
- `∫₀¹ e^(-x²) dx ≈ 0.7468` (Gaussian integral - no closed form!)
- `∫₀¹ √(1-x²) dx = π/4` (Area of quarter circle)
- `∫₀^∞ e^(-x) dx = 1` (Exponential integral)

### 3. 💰 Option Pricing & Gambler's Ruin

#### European Call Option (Black-Scholes Style)

Simulate stock price paths using Geometric Brownian Motion:

$$S_T = S_0 \cdot \exp\left((r - \frac{\sigma^2}{2})T + \sigma\sqrt{T}Z\right)$$

Where Z ~ N(0,1). The option price is the discounted expected payoff.

#### Gambler's Ruin Problem

A gambler starts with $10, wants to reach $20. Each round: win $1 with probability p, lose $1 with probability (1-p).

**Key insight:** Even with p = 50% (fair game), the success rate is only 50%!

```
   Win Prob |   Ruin Prob |  Theoretical |  Success Rate
-----------+-------------+--------------+--------------
        40% |      98.30% |       98.30% |        1.70%
        50% |      50.00% |       50.00% |       50.00%
        60% |       1.70% |        1.70% |       98.30%
```

### 4. 🚶 Random Walk

Visualize the "drunkard's walk" in 1D and 2D:

```
   Position
     5 │                     ─   ─       ─                 
     4 │                    ─ ─ ─ ─ ─ ─ ─ ─                
     3 │                   ─   ─   ─ ─ ─   ─   ─           
     2 │  ─ ─             ─                 ─ ─ ─          
     1 │ ─ ─ ─         ─ ─                   ─   ─         
     0 │●     ─ ─     ─ ─                         ─       ◆
    -1 │       ─ ─   ─                             ─   ─ ─ 
    -2 │          ─ ─                               ─ ─ ─  
       └───────────────────────────────────────────────────→ Steps
```

**Interesting facts:**
- Expected position after n steps: 0
- Standard deviation: √n
- 1D/2D random walks return to origin with probability 1
- 3D random walks return to origin with probability ≈ 34%

## 🔬 Theory

### Convergence Rate

Monte Carlo methods have a convergence rate of O(1/√n), meaning:
- To halve the error, you need **4x more samples**
- This rate is **independent of dimension** (unlike grid-based methods)

### When to Use Monte Carlo

✅ **Good for:**
- High-dimensional integrals (10+ dimensions)
- Complex probability distributions
- Problems with irregular boundaries
- Quick estimates with uncertainty bounds

❌ **Not ideal for:**
- Low-dimensional smooth functions (use quadrature)
- Deterministic problems with efficient algorithms

## 🛠️ Project Structure

```
monte_carlo_fun/
├── Cargo.toml              # Dependencies
├── README.md               # This file
└── src/
    ├── main.rs             # Interactive menu
    ├── pi_estimate.rs      # π estimation example
    ├── integration.rs      # Monte Carlo integration
    ├── option_pricing.rs   # Option pricing & gambler's ruin
    └── random_walk.rs      # Random walk simulation
```

## 📦 Dependencies

```toml
[dependencies]
rand = "0.8"        # Random number generation
rand_distr = "0.4"  # Probability distributions
```

## 🎓 Learning Resources

- [Wikipedia: Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method)
- [Monte Carlo Methods in Financial Engineering](https://www.springer.com/gp/book/9780387004518) by Paul Glasserman
- [The Art of Computer Programming, Vol 2](https://www-cs-faculty.stanford.edu/~knuth/taocp.html) by Donald Knuth

## 🤝 Contributing

Contributions are welcome! Some ideas:
- Add importance sampling for variance reduction
- Implement Quasi-Monte Carlo (low-discrepancy sequences)
- Add more exotic options (Asian, Barrier)
- Visualize convergence with plots

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Inspired by the elegance of probabilistic algorithms
- Built with Rust for safety and performance
- Perfect for learning numerical methods

---

**⭐ If you found this helpful, please star the repository!**

*"The generation of random numbers is too important to be left to chance."* — Robert R. Coveyou
