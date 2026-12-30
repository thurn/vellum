// Generated from the card store by `just card header`: notes go below the end marker.
//! The Caves of Androzani {3}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Put two stun counters on each of up to two target tapped creatures.
//! II, III — For each non-Saga permanent, choose a counter on it. You may put an additional counter
//! of that kind on that permanent.
//! IV — Search your library for a Doctor card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheCavesOfAndrozani
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&add_counters(target(), CounterKind::Stun, 2)),
        Ability::chapters::<2, 3>().effect(&Effect::Choice(ChoiceEffect::AddOneCounterEach(
            Filter::Not(&Filter::Subtype(Subtype::Saga)),
        ))),
        Ability::chapter(4).effect(&search(
            you(),
            Filter::Subtype(Subtype::Doctor),
            Found::RevealToHand,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
