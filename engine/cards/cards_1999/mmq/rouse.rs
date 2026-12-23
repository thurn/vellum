// Generated from the card store by `just card header`: notes go below the end marker.
//! Rouse {1}{B}
//! Instant
//!
//! If you control a Swamp, you may pay 2 life rather than pay this spell's mana cost.
//! Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft f6d0bfd86ffd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rouse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        ManaCost::NONE,
        &[CostPart::Life(2)],
    )])
    .card();
