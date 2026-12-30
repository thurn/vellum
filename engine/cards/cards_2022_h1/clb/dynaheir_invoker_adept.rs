// Generated from the card store by `just card header`: notes go below the end marker.
//! Dynaheir, Invoker Adept {1}{U}{R}{W}
//! Legendary Creature — Human Wizard, 4/4
//!
//! Haste
//! You may activate abilities of other creatures you control as though those creatures had haste.
//! {T}: When you next activate an ability that isn't a mana ability this turn by spending four or
//! more mana to activate it, copy that ability. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AS_THOUGH_HASTY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::Other(&permanents(creature_you_control())),
        rule: PermanentRule::ActivateAsThoughHasty,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::DynaheirInvokerAdept
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&AS_THOUGH_HASTY),
        Ability::activated(Cost::TAP).effect(&delay(2)),
        Ability::triggered(&Trigger::activates_spending(Players::You, 4).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
