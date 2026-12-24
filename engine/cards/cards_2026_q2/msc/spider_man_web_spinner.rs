// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, Web-Spinner {3}{R}
//! Legendary Creature — Spider Human Hero, 2/3
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Haste (This creature can attack and {T} as soon as he comes under your control.)
//! Whenever Spider-Man attacks, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread a583eb31ddc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManWebSpinner
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
