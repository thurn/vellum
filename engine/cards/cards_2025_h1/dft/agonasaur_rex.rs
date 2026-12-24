// Generated from the card store by `just card header`: notes go below the end marker.
//! Agonasaur Rex {3}{G}{G}
//! Creature — Dinosaur, 8/8
//!
//! Trample
//! Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
//! When you cycle this card, put two +1/+1 counters on up to one target creature or Vehicle. It
//! gains trample and indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgonasaurRex
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cycling(mana("{2}{G}")),
        Ability::when_cycled(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        )),
    ])
    .card();
