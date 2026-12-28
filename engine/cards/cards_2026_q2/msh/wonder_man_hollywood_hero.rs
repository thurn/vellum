// Generated from the card store by `just card header`: notes go below the end marker.
//! Wonder Man, Hollywood Hero {3}{R}{R}
//! Legendary Creature — Human Performer Hero, 4/4
//!
//! Flying
//! Each power-up ability of permanents you control can be activated an additional time.
//! Power-up — {5}{R}{R}: Put two +1/+1 counters on Wonder Man. (Activate each power-up ability only
//! . . . once? Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each power-up ability of permanents you control can be activated an additional time."
static POWER_UP_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraPowerUpActivations(1),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WonderManHollywoodHero
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&POWER_UP_AGAIN),
        Ability::activated(Cost::mana(mana("{5}{R}{R}")))
            .power_up()
            .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
