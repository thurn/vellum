// Generated from the card store by `just card header`: notes go below the end marker.
//! Presumed Dead {1}{B}
//! Instant
//!
//! Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to
//! the battlefield under its owner's control and suspect it." (A suspected creature has menace and
//! can't block.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The granted "When this creature dies, return it to the battlefield under its owner's control
/// and suspect it."
const RETURNS_SUSPECTED: Ability = Ability::triggered(&Trigger::DIES).effect(&sequence(&[
    return_to_battlefield(this_card_in_graveyard()),
    Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
        those(),
    ))),
]));

pub static CARD: CardDef = Printed::PresumedDead
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[RETURNS_SUSPECTED])
    .wordings(&[Wording::of_grant(0).joined(&[Join::And])])
    .card();
