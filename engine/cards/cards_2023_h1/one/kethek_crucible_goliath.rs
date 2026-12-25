// Generated from the card store by `just card header`: notes go below the end marker.
//! Kethek, Crucible Goliath {2}{B}{R}
//! Legendary Creature — Phyrexian Beast, 4/4
//!
//! At the beginning of your end step, you may sacrifice another creature. If you do, reveal cards
//! from the top of your library until you reveal a nonlegendary creature card with lesser mana
//! value, put it onto the battlefield, then put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A nonlegendary creature card with lesser mana value" than the sacrificed creature.
const LESSER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    Filter::stat(
        Stat::ManaValue,
        Comparison::LessThan,
        StatValue::Amount(&Amount::ManaValue(Objects::Sacrificed)),
    ),
]);

pub static CARD: CardDef = Printed::KethekCrucibleGoliath
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            if_then(
                Condition::Did,
                &reveal_until_then(
                    you(),
                    LESSER,
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                        matches: 1,
                    },
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
