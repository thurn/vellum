// Generated from the card store by `just card header`: notes go below the end marker.
//! Fin Fang Foom {2}{R}{R}
//! Legendary Creature — Alien Dragon Villain, 3/5
//!
//! Flying
//! Whenever you cast an instant or sorcery spell that targets an artifact or land, copy that spell.
//! You may choose new targets for the copy. Put two +1/+1 counters on Fin Fang Foom.
// End of the generated card header.
// Provisional (unread 38ff642b07f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::LAND),
                    ]),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::FinFangFoom
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        copy_spell(Objects::TriggeredOn),
        add_counters(this(), CounterKind::PlusOne, 2),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
