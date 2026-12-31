// Generated from the card store by `just card header`: notes go below the end marker.
//! All Hallow's Eve {2}{B}{B}
//! Sorcery
//!
//! Exile All Hallow's Eve with two scream counters on it.
//! At the beginning of your upkeep, if this card is exiled with a scream counter on it, remove a
//! scream counter from it. If there are no more scream counters on it, put it into your graveyard
//! and each player returns all creature cards from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED_SCREAMING: Condition = Condition::Is(
    Objects::This,
    Filter::All(&[
        Filter::InZone(Zone::Exile),
        with_counter(CounterKind::Scream),
    ]),
);

pub static CARD: CardDef = Printed::AllHallowsEve
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(this()),
            add_counters(those(), CounterKind::Scream, 2),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_zones(ZoneSet::of(Zone::Exile))
            .only_if(&EXILED_SCREAMING)
            .effect(&sequence(&[
                remove_counters(this(), CounterKind::Scream, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Scream),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                    &sequence(&[
                        put_into_graveyard(Objects::This),
                        Effect::OwnersPut(&return_to_battlefield(cards_in(
                            Zone::Graveyard,
                            &each_player(),
                            Filter::Types(Types::CREATURE),
                        ))),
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
