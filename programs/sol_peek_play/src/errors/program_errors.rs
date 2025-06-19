//! Custom error definitions for the TSST Protocol
//!
//! This module defines all custom errors that can be returned by the program.
//! Each error is associated with a descriptive message that explains the error condition.

use anchor_lang::prelude::*;

/// Custom error types for the TSST Protocol
#[error_code]
pub enum CustomErrors {
    /// Error thrown when the number of addresses doesn't match the number of percentages
    #[msg("Error: The number of addresses does not match the number of percentages")]
    LengthMismatch,

    /// Error thrown when the total percentage exceeds 100%
    #[msg("Error: total percentage already exceeded the 100% please pass a lower percentage")]
    PercentageOverflow,

    // Claim-related errors
    /// Error thrown when the claim amount is less than the minimum required (0.01 SOL)
    #[msg("Amount should be greater than 0.01 sol")]
    LessAmountThanGasFees,

    /// Error thrown when there are no funds available to claim
    #[msg("You have zero to claim!")]
    ZeroClaim,

    /// Error thrown when the user is not eligible to make a claim
    #[msg("You are not eligible for claim!")]
    NotEligible,

    // Deposit-related errors
    /// Error thrown when an incorrect deposit amount is provided
    #[msg("Deposit Correct Amount!")]
    DepositCorrectAmount,

    /// Error thrown when attempting to deposit after the counter has ended
    #[msg("Can't deposit after counter ended!")]
    CounterEnded,

    /// Error thrown when winner is called before the counter has ended
    #[msg("Winner can only be called after the counter is ended!")]
    CounterNotEnded,

    /// Error thrown when invalid addresses are provided
    #[msg("Enter correct addresses!")]
    EnterCorrectAddresses,

    /// Error thrown when there are insufficient funds for an operation
    #[msg("Insufficient funds!")]
    InsufficientFunds,

    /// Error thrown when attempting to deposit after the game has ended
    #[msg("Game already ended.")]
    NoDepositAfterGameEnd,

    // Game end errors
    /// Error thrown when attempting to end a game that hasn't ended yet
    #[msg("The current game has not ended yet.")]
    GameNotEnded,

    // Program initialization errors
    /// Error thrown when an invalid address string is provided
    #[msg("Invalid address string provided.")]
    InvalidAddress,

    /// Error thrown when an unauthorized user attempts an action
    #[msg("Only the owner can perform this action")]
    Unauthorized,

    // Winner-related errors
    /// Error thrown when attempting to announce a winner when one has already been announced
    #[msg("The winner has already been announced.")]
    WinnerAnnouncedError,

    /// Error thrown when attempting to perform an action before the first deposit
    #[msg("Game not started yet")]
    CallBeforeFirstDeposit,

    /// Error thrown when an address that hasn't participated in the game is referenced
    #[msg("Invalid address! not participated in game.")]
    AddressNotParticipated,

    /// Error thrown when the current price is not high enough to proceed
    #[msg("Current price is not higher than the last recorded SOL price.")]
    PriceNotHighEnough,
    /// Error thrown when the price feed is invalid or not found
    #[msg("Invalid price feed provided.")]
    InvalidPriceFeed,
    /// Error thrown when the price feed data is too old
    #[msg("Price feed data is too old.")]
    StalePriceFeed,
    /// Error thrown when the game is not started yet
    #[msg("Game has not started yet.")]
    GameNotStarted,
    /// Error thrown when the claim amount is below the minimum required claimable amount
    #[msg("Claim amount is below the minimum required claimable amount.")]
    BelowMinimumClaim,
    /// Error thrown when the user has already claimed their deposit
    #[msg("User has already claimed their deposit.")]
    AlreadyClaimed,
    /// Error thrown when the referrer is invalid
    #[msg("Invalid referrer provided.")]
    InvalidReferrer,
    /// Error thrown when the provided top depositor account does not match stored record
    #[msg("Provided top depositor account does not match recorded top depositor.")]
    TopDepositorAccountMismatch,
    /// Error thrown when a required top depositor account is missing in the accounts list
    #[msg("Required top depositor account not provided.")]
    MissingTopDepositorAccount,
    /// Error thrown when the math operation results in an overflow or underflow
    #[msg("Math operation resulted in an overflow or underflow.")]
    MathError,
    /// Error thrown when there is nothing to claim
    #[msg("There is nothing to withdraw.")]
    NothingToWithdraw
}
