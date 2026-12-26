// Generated from the card store by `just card header`: notes go below the end marker.
//! Risk Factor {2}{R}
//! Instant
//!
//! Target opponent may have Risk Factor deal 4 damage to them. If that player doesn't, you draw
//! three cards.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
pub static CARD: CardDef = Printed::RiskFactor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::May {
                player: Players::Target(SpecIx::new(0)),
                effect: &deal_damage_to(target_player(), 4),
            },
            if_then(Condition::Not(&Condition::Did), &draw(you(), 3)),
        ]))])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
