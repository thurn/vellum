// Generated from the card store by `just card header`: notes go below the end marker.
//! Mugging {R}
//! Sorcery
//!
//! Mugging deals 2 damage to target creature. That creature can't block this turn.
// End of the generated card header.
// Provisional (unread ae915c30cc1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mugging
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
