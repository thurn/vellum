// Generated from the card store by `just card header`: notes go below the end marker.
//! Moritte of the Frost {2}{G}{U}{U}
//! Legendary Snow Creature — Shapeshifter, 0/0
//!
//! Changeling (This card is every creature type.)
//! You may have Moritte enter as a copy of a permanent you control, except it's legendary and snow
//! in addition to its other types and, if it's a creature, it enters with two additional +1/+1
//! counters on it and has changeling.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoritteOfTheFrost
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Whose(&Players::You),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
        (4, Reference::It),
        (5, Reference::It),
    ])])
    .excepts(&[
        CopyException(&[
            CopyChange::WithSupertypes(Supertypes::LEGENDARY.union(Supertypes::SNOW)),
            CopyChange::IfCreature {
                except: ExceptIx::new(1),
                counter: CounterKind::PlusOne,
                count: 2,
            },
        ]),
        // What it has only as a creature.
        CopyException(&[CopyChange::AddKeywords(Keywords::CHANGELING)]),
    ])
    .card();
