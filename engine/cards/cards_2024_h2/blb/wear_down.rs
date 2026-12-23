// Generated from the card store by `just card header`: notes go below the end marker.
//! Wear Down {1}{G}
//! Sorcery
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Destroy target artifact or enchantment. If the gift was promised, instead destroy two target
//! artifacts and/or enchantments.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

const ARTIFACT_OR_ENCHANTMENT: Filter = Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT));

pub static CARD: CardDef = Printed::WearDown
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(ARTIFACT_OR_ENCHANTMENT).unless_paid(CastingKind::Gift),
            TargetSpec::exactly(2, TargetKind::Permanent, ARTIFACT_OR_ENCHANTMENT)
                .if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            if_else(
                Condition::Paid(CastingKind::Gift),
                &destroy(nth_target(1)),
                &destroy(target()),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();
