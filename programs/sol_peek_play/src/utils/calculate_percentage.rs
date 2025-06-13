/// Calculates a percentage of a given amount.
pub fn calculate_percentage(amount: u64, percentage: u64) -> u64 {
    (amount as f64 * (percentage as f64 / 100.0)) as u64
}
