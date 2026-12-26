//! The editions a user can choose, by the names the command line takes.

use format198x_commodore_amiga_amos::Edition;

/// Every edition: what the user types, the edition, and the release that it
/// stands for.
const EDITIONS: [(&str, Edition, &str); 3] = [
    ("easy", Edition::EasyAmos, "Easy AMOS 1.01"),
    ("amos", Edition::Amos, "AMOS The Creator 1.1"),
    ("pro", Edition::AmosPro, "AMOS Professional 2.00"),
];

/// The edition called `name`, and the release that it stands for.
pub fn named(name: &str) -> Result<(Edition, &'static str), String> {
    EDITIONS
        .iter()
        .find(|(id, ..)| *id == name)
        .map(|(_, edition, release)| (*edition, *release))
        .ok_or_else(|| format!("unknown edition '{name}': choose easy, amos or pro"))
}
