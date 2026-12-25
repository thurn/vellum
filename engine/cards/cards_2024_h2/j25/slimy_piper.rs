// Generated from the card store by `just card header`: notes go below the end marker.
//! Slimy Piper {1}{G}
//! Creature — Fungus Bard, 2/1
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn. If you control four or more
//! creatures, it gets +2/+2 and gains indestructible until end of turn instead. (Damage and effects
//! that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread f0b70db42d8d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlimyPiper
    .abilities(&[whenever_attacks(&if_else(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ),
        &modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ),
        &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
