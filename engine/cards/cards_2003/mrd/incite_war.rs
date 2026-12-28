// Generated from the card store by `just card header`: notes go below the end marker.
//! Incite War {2}{R}
//! Instant
//!
//! Choose one —
//! • Creatures target player controls attack this turn if able.
//! • Creatures you control gain first strike until end of turn.
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InciteWar
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: target_player(),
                    // "You" is the player the rule change is for, the target.
                    what: Governed::MustAttack(permanents(Filter::All(&[creature(), yours()]))),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[creature(), yours()])),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card();
