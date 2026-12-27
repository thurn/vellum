// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodlurker Mimic {1}{B/G}
//! Creature — Shapeshifter, 2/1
//!
//! Whenever you cast a spell that's both black and green, this creature has base power and
//! toughness 4/5 until end of turn and gains wither until end of turn. (It deals damage to
//! creatures in the form of -1/-1 counters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Filter = Filter::All(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::GREEN)]);

pub static CARD: CardDef = Printed::WoodlurkerMimic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, BOTH)).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::WITHER),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
