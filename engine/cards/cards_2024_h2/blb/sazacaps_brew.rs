// Generated from the card store by `just card header`: notes go below the end marker.
//! Sazacap's Brew {1}{R}
//! Instant
//!
//! Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a tapped 1/1 blue Fish creature token before its other effects.)
//! As an additional cost to cast this spell, discard a card.
//! Target player draws two cards. If the gift was promised, target creature you control gets +2/+0
//! until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, GIFT_A_TAPPED_FISH};

pub static CARD: CardDef = Printed::SazacapsBrew
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::permanent(creature_you_control()).if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_TAPPED_FISH),
            draw(target_player(), 2),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &modify(
                    nth_target(1),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FISH]);
