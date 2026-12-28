// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamebreak {R}{R}{R}
//! Sorcery
//!
//! Flamebreak deals 3 damage to each creature without flying and each player. Creatures dealt
//! damage this way can't be regenerated this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flamebreak
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            amount: Amount::Fixed(3),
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
    .card();
