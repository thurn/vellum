// Generated from the card store by `just card header`: notes go below the end marker.
//! Companion of the Trials {2}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Flying
//! {1}{W}: Untap target creature. Activate only if you control a Gideon planeswalker.
// End of the generated card header.
// Provisional (unread 1eb31bdde423, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompanionOfTheTrials
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Gideon),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();
