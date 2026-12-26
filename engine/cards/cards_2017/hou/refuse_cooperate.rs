// Generated from the card store by `just card header`: notes go below the end marker.
//! Refuse {3}{R}
//! Instant
//!
//! Refuse deals damage to target spell's controller equal to that spell's mana value.
//!
//! Cooperate {2}{U}
//! Instant
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Copy target instant or sorcery spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RefuseCooperate,
    PrintedShape::Refuse,
    &[
        Printed::Refuse.abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::All(&[])))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(controller_of(target())),
                amount: Amount::ManaValue(target()),
            })]),
        Printed::Cooperate
            .abilities(&[Ability::spell()
                .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
                .effect(&copy_spell(target()))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
