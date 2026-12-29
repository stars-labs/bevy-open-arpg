//! Lets simulated players go through the game and prints what happened to them; see
//! `docs/BALANCE.md`.
fn main() {
    bevy_open_arpg::harness::balance(std::env::args().skip(1));
}
