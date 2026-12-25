// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaalia of the Vast {1}{R}{W}{B}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Flying
//! Whenever Kaalia attacks an opponent, you may put an Angel, Demon, or Dragon creature card from
//! your hand onto the battlefield tapped and attacking that opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Subtype(Subtype::Demon),
        Filter::Subtype(Subtype::Dragon),
    ]),
]);
static ATTACKS_AN_OPPONENT: Trigger = Trigger::ATTACKS.attacking(Players::EachOpponent);

pub static CARD: CardDef = Printed::KaaliaOfTheVast
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&ATTACKS_AN_OPPONENT).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), CREATURES),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: true,
                linked: false,
                attacking: Some(Attacking::ThatPlayer),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
