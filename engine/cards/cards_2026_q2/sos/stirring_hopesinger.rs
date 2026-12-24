// Generated from the card store by `just card header`: notes go below the end marker.
//! Stirring Hopesinger {2}{W}
//! Creature — Bird Bard, 1/3
//!
//! Flying, lifelink
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1
//! counter on each creature you control.
// End of the generated card header.
// Provisional (unread 175250264f9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::StirringHopesinger
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
