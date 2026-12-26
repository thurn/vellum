// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Regal Gorgon {5}{B}{G}
//! Legendary Planeswalker — Vraska, loyalty 5
//!
//! +2: Put a +1/+1 counter on up to one target creature. That creature gains menace until end of
//! turn.
//! −3: Destroy target creature.
//! −10: For each creature card in your graveyard, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::VraskaRegalGorgon
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::MENACE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-10)).effect(&Effect::AddCounters {
            objects: permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature())),
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
