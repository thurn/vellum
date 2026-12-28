// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo, Perceptive Prodigy {2}{U}
//! Legendary Creature — Human Hero, 1/4
//!
//! Vigilance
//! {1}, {T}: Copy target activated or triggered ability you control from a creature source. You may
//! choose new targets for the copy. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoPerceptiveProdigy
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
        .target(&TargetSpec::one(
            TargetKind::Ability,
            Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&copy_spell(target()))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
