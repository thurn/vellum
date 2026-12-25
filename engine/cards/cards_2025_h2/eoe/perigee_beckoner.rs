// Generated from the card store by `just card header`: notes go below the end marker.
//! Perigee Beckoner {4}{B}
//! Creature — Horror, 4/5
//!
//! When this creature enters, until end of turn, another target creature you control gets +2/+0 and
//! gains "When this creature dies, return it to the battlefield tapped under its owner's control."
//! Warp {1}{B} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The granted "When this creature dies, return it to the battlefield tapped under its owner's
/// control."
const RETURNS: Ability =
    Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
        objects: this_card_in_graveyard(),
        under: None,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }));

pub static CARD: CardDef = Printed::PerigeeBeckoner
    .abilities(&[when_enters(&modify(
        target(),
        &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        Duration::EndOfTurn,
    ))
    .target(
        &TargetSpec::permanent(Filter::All(&[Filter::Types(Types::CREATURE), yours()])).other(),
    )])
    .grants(&[RETURNS])
    .casting(&[CastingOption::warp(mana("{1}{B}"))])
    .card();
