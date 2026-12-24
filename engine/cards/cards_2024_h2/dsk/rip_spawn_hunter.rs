// Generated from the card store by `just card header`: notes go below the end marker.
//! Rip, Spawn Hunter {2}{G}{W}
//! Legendary Creature — Human Survivor, 4/4
//!
//! Survival — At the beginning of your second main phase, if Rip is tapped, reveal the top X cards
//! of your library, where X is its power. Put any number of creature and/or Vehicle cards with
//! different powers from among them into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipSpawnHunter
    .abilities(&[Ability::triggered(
        &const { Trigger::first_step(TurnStep::PostcombatMain, Players::You) },
    )
    .only_if(&const { Condition::Is(this(), Filter::Tapped) })
    .effect(&dig_looking(
        you(),
        Amount::Power(this()),
        Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: true,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
            to: PutTo::Hand { reveal: false },
            different: Some(Quality::Power),
        }),
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
