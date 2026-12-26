// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Scriptures {2}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Put a +1/+1 counter on up to one target creature. That creature becomes an artifact in
//! addition to its other types.
//! II — Destroy all nonartifact creatures.
//! III — Exile all opponents' graveyards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianScriptures
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::ARTIFACT)],
                    Duration::Indefinite,
                ),
            ])),
        Ability::chapter(2).effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ])))),
        Ability::chapter(3).effect(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Whose(&Players::EachOpponent),
        })),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
