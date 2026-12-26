// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror March {5}{R}
//! Enchantment
//!
//! Whenever a nontoken creature you control enters, flip a coin until you lose a flip. For each
//! flip you won, create a token that's a copy of that creature. Those tokens gain haste. Exile them
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_OF_YOURS: Filter = Filter::All(&[creature(), yours(), nontoken()]);
const ONE_OF_YOURS_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(NONTOKEN_OF_YOURS),
);

pub static CARD: CardDef = Printed::MirrorMarch
    .abilities(&[
        Ability::triggered(&ONE_OF_YOURS_ENTERS).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::FlipUntilLoss),
            create_copies_arriving(
                you(),
                Objects::TriggeredOn,
                Amount::ThatMany,
                None,
                &Arrival::NONE,
            ),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
