// Generated from the card store by `just card header`: notes go below the end marker.
//! Powerbalance {R}{R}
//! Enchantment
//!
//! Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, you
//! may cast that card without paying its mana cost if the two spells have the same mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_MANA_VALUE: Condition = Condition::Compare(
    Amount::ManaValue(those()),
    Comparison::Equal,
    Amount::ManaValue(Objects::TriggeredOn),
);

pub static CARD: CardDef = Printed::Powerbalance
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[
                may(you(), &reveal(top_of_library(&Players::You, 1))),
                if_then(
                    if_you_do(),
                    &if_then(SAME_MANA_VALUE, &may_cast_free(you(), those())),
                ),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BALANCE: &str = Card::Powerbalance;
    const THOPTER: &str = Card::Ornithopter;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A revealed land has the mana value of a free spell and is not cast")
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[BALANCE])
                .hand(P1, &[THOPTER])
                .library(P0, &[ISLAND])
                .library(P1, &[ISLAND, ISLAND])
                .actions(&[
                    THEM.casts(THOPTER),
                    Resolve,
                    ME.yes(),
                    ME.has_cards(Zone::Library, 1),
                    ME.controls(ISLAND, 0),
                    Resolve,
                ]),
        ];
}
