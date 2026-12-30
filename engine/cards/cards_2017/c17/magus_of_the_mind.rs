// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Mind {4}{U}{U}
//! Creature — Human Wizard, 4/5
//!
//! {U}, {T}, Sacrifice this creature: Shuffle your library, then exile the top X cards, where X is
//! one plus the number of spells cast this turn. Until end of turn, you may play lands and cast
//! spells from among cards exiled this way without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheMind
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                shuffle(you()),
                exile(top_of_library_amount(
                    &Players::You,
                    &Amount::Plus(1, &Amount::SpellsCast(Players::EachPlayer)),
                )),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().free(),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
