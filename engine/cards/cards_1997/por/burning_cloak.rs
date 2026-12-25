// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Cloak {R}
//! Sorcery
//!
//! Target creature gets +2/+0 until end of turn. Burning Cloak deals 2 damage to that creature.
// End of the generated card header.
// Provisional (unread 0a0bcc4dacbd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningCloak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
