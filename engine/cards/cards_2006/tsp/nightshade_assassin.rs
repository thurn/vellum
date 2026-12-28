// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightshade Assassin {2}{B}{B}
//! Creature — Human Assassin, 2/1
//!
//! First strike
//! When this creature enters, you may reveal X black cards in your hand. If you do, target creature
//! gets -X/-X until end of turn.
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightshadeAssassin
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                filter: Filter::Colors(Colors::BLACK),
            }),
            if_then(
                Condition::Did,
                &modify(
                    target(),
                    &[Modification::minus_pt_by(
                        &Amount::ThatMany,
                        &Amount::ThatMany,
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))
        .target(&TargetSpec::creature()),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
