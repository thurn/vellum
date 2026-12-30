// Generated from the card store by `just card header`: notes go below the end marker.
//! The Day of the Doctor {3}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Exile cards from the top of your library until you exile a legendary card. You may
//! play that card for as long as this Saga remains on the battlefield. Put the rest of those exiled
//! cards on the bottom of your library in a random order.
//! IV — Choose up to three Doctors. You may exile all other creatures. If you do, this Saga deals
//! 13 damage to you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIG: Effect = sequence(&[
    Effect::ExileUntil {
        player: you(),
        matching: ExileMatch::Card {
            filter: Filter::Supertypes(Supertypes::LEGENDARY),
            below: None,
        },
        when_found: &permit_cast(
            you(),
            those(),
            Duration::WhileSource(SourceBound::REMAINS),
            CastTerms::PLAIN.played(),
        ),
    },
    // The exiling stops at the first legendary card, so the others are those that aren't.
    put_into_library(
        Objects::Matching(
            &Objects::Those,
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
        ),
        LibraryPosition::BottomRandom,
    ),
]);

pub static CARD: CardDef = Printed::TheDayOfTheDoctor
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&DIG),
        Ability::chapter(4).effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: permanents(Filter::Subtype(Subtype::Doctor)),
                count: Amount::Fixed(3),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            may(
                you(),
                &sequence(&[
                    exile(except_those(&permanents(creature()))),
                    Effect::DealDamage {
                        to: Recipients::Players(you()),
                        amount: Amount::Fixed(13),
                    },
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
