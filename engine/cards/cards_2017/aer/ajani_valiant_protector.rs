// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Valiant Protector {4}{G}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +2: Put two +1/+1 counters on up to one target creature.
//! +1: Reveal cards from the top of your library until you reveal a creature card. Put that card
//! into your hand and the rest on the bottom of your library in a random order.
//! −11: Put X +1/+1 counters on target creature, where X is your life total. That creature gains
//! trample until end of turn.
// End of the generated card header.
// Provisional (unread 635b10ea9c40, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjaniValiantProtector
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::activated(Cost::loyalty(1)).effect(&reveal_until_then(
            you(),
            Filter::Types(Types::CREATURE),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
        Ability::activated(Cost::loyalty(-11))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Life(Players::You),
                },
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))]),
        Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
    ])
    .card();
