// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Rimerunner {2}{R}
//! Snow Creature — Goblin Warrior, 2/2
//!
//! {T}: Target creature can't block this turn.
//! {S}: This creature gains haste until end of turn. ({S} can be paid with one mana from a snow
//! source.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRimerunner
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{S}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
