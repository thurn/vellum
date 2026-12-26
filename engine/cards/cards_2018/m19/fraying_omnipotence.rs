// Generated from the card store by `just card header`: notes go below the end marker.
//! Fraying Omnipotence {3}{B}{B}
//! Sorcery
//!
//! Each player loses half their life, then discards half the cards in their hand, then sacrifices
//! half the creatures they control of their choice. Round up each time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrayingOmnipotence
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Half {
                    of: &Amount::Life(Players::ThatPlayer),
                    round_up: true,
                },
            },
        ),
        for_each_player(
            each_player(),
            &Effect::Discard {
                player: that_player(),
                count: Amount::Half {
                    of: &Amount::Count(&hand_of(&Players::ThatPlayer)),
                    round_up: true,
                },
            },
        ),
        // Every player chooses, then all the creatures are sacrificed at once.
        sacrifice_half(
            Players::EachPlayer,
            Filter::Types(Types::CREATURE),
            &Amount::Count(&permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::CREATURE),
            )),
            true,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Then]).refers(&[
        (0, Reference::The(ReferenceNoun::Card)),
        (1, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
