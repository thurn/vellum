// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Justiciar {2}{W}{W}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, detain up to two target creatures your opponents control. (Until your
//! next turn, those creatures can't attack or block and their activated abilities can't be
//! activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::AzoriusJusticiar
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, THEIRS))
        .effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Detain(target()),
        )))])
    .card();
