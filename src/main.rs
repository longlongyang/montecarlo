//! # Monte Carlo Methods Explorer
//!
//! An interactive Rust project for learning Monte Carlo methods through fun examples.
//! Run `cargo run` and select different examples from the menu.

mod integration;
mod option_pricing;
mod pi_estimate;
mod random_walk;

use std::io::{self, Write};

fn main() {
    println!("\n🎲 ========================================== 🎲");
    println!("   Welcome to Monte Carlo Methods Explorer!");
    println!("🎲 ========================================== 🎲\n");

    loop {
        print_menu();

        let choice = get_user_input("Enter your choice (1-5): ");

        match choice.trim() {
            "1" => {
                println!("\n🥧 [Example 1] Estimate π using Monte Carlo\n");
                pi_estimate::run_demo();
            }
            "2" => {
                println!("\n📐 [Example 2] Monte Carlo Integration\n");
                integration::run_demo();
            }
            "3" => {
                println!("\n💰 [Example 3] Option Pricing & Gambler's Ruin\n");
                option_pricing::run_demo();
            }
            "4" => {
                println!("\n🚶 [Example 4] Random Walk Simulation\n");
                random_walk::run_demo();
            }
            "5" | "q" | "Q" => {
                println!("\n👋 Thanks for exploring! Hope you enjoyed learning Monte Carlo!\n");
                break;
            }
            _ => {
                println!("\n⚠️  Invalid option. Please enter a number between 1-5\n");
            }
        }

        println!("\nPress Enter to continue...");
        let _ = get_user_input("");
    }
}

/// Print the main menu
fn print_menu() {
    println!("╔══════════════════════════════════════════════╗");
    println!("║           🎯 Select an Example               ║");
    println!("╠══════════════════════════════════════════════╣");
    println!("║  1. 🥧 Estimate π (Classic Introduction)     ║");
    println!("║  2. 📐 Monte Carlo Integration               ║");
    println!("║  3. 💰 Option Pricing & Gambler's Ruin       ║");
    println!("║  4. 🚶 Random Walk Simulation                ║");
    println!("║  5. 🚪 Exit                                  ║");
    println!("╚══════════════════════════════════════════════╝");
}

/// Get user input from stdin
fn get_user_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input
}
