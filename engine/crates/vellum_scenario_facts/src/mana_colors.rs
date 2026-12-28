//! The colors that "mana in any combination of" some colors offers.

use vellum_card::ManaGain;
use vellum_card::{Colors, Effect, KeptManaInColors};

/// The numbers of the colors `effect` offers for each mana, in the order of [`Colors::EACH`], or
/// none where it offers all five or adds no such mana.
pub(crate) fn fact(effect: &Effect) -> Vec<u8> {
    match *effect {
        Effect::Mana(
            ManaGain::InAnyCombination { colors, .. }
            | ManaGain::KeptInColors(KeptManaInColors { colors, .. }),
        ) if colors != Colors::ALL => (0..5).filter(|i| colors.0 & (1 << i) != 0).collect(),
        _ => Vec::new(),
    }
}
