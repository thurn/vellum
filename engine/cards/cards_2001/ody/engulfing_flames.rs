// Generated from the card store by `just card header`: notes go below the end marker.
//! Engulfing Flames {R}
//! Instant
//!
//! Engulfing Flames deals 1 damage to target creature. It can't be regenerated this turn.
//! Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngulfingFlames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Regenerate(those()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
