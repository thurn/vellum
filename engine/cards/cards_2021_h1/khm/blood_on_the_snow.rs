// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood on the Snow {4}{B}{B}
//! Snow Sorcery
//!
//! Choose one —
//! • Destroy all creatures.
//! • Destroy all planeswalkers.
//! Then return a creature or planeswalker card with mana value X or less from your graveyard to the
//! battlefield, where X is the amount of {S} spent to cast this spell. ({S} is mana from a snow
//! source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Then return a creature or planeswalker card with mana value X or less from your graveyard to
/// the battlefield".
const RETURN: Effect = sequence(&[
    choose(
        you(),
        cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Paid(PaidAmount::SnowManaSpent)),
                ),
            ]),
        ),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    return_to_battlefield(those()),
]);

pub static CARD: CardDef = Printed::BloodOnTheSnow
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[destroy(permanents(Filter::Types(Types::CREATURE))), RETURN]),
            &[],
        ),
        Mode::new(
            &sequence(&[
                destroy(permanents(Filter::Types(Types::PLANESWALKER))),
                RETURN,
            ]),
            &[],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
