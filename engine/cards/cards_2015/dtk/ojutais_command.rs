// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai's Command {2}{W}{U}
//! Instant
//!
//! Choose two —
//! • Return target creature card with mana value 2 or less from your graveyard to the battlefield.
//! • You gain 4 life.
//! • Counter target creature spell.
//! • Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OjutaisCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &return_to_battlefield(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        mana_value_at_most(2),
                    ]),
                )],
            ),
            Mode::new(&gain_life(you(), 4), &[]),
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::Types(Types::CREATURE),
                )],
            ),
            Mode::new(&draw(you(), 1), &[]),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
