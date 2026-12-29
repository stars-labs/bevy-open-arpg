//! Plays a script offscreen and saves the frames it asks for; see `harness`.
fn main() {
    bevy_open_arpg::harness::capture(std::env::args().skip(1));
}
