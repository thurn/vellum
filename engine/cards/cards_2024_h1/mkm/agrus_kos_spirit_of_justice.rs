// Generated from the card store by `just card header`: notes go below the end marker.
//! Agrus Kos, Spirit of Justice {2}{R}{W}
//! Legendary Creature — Spirit Detective, 2/4
//!
//! Double strike, vigilance
//! Whenever Agrus Kos enters or attacks, choose up to one target creature. If it's suspected, exile
//! it. Otherwise, suspect it. (A suspected creature has menace and can't block.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::AgrusKosSpiritOfJustice
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&if_else(
            Condition::Is(target(), Filter::Suspected),
            &exile(target()),
            &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                target(),
            ))),
        ))])
    .card();
