// Generated from the card store by `just card header`: notes go below the end marker.
//! Rehearsed Debater {2}{W}
//! Creature — Djinn Bard, 3/3
//!
//! Vigilance
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature
//! gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 66e0e1e8ed39, rulings, ui): `just set debt` says what is left to settle.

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

pub static CARD: CardDef = Printed::RehearsedDebater
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
