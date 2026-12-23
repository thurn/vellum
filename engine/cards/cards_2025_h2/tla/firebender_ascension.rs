// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebender Ascension {1}{R}
//! Enchantment
//!
//! When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1.
//! Whenever a creature you control attacking causes a triggered ability of that creature to
//! trigger, put a quest counter on this enchantment. Then if it has four or more quest counters on
//! it, you may copy that ability. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.abilities(&[firebending(1)]).card();

pub static CARD: CardDef = Printed::FirebenderAscension
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::AbilityTriggers {
                cause: Cause::Attacking,
            },
            vellum_card::Subject::A(creature_you_control()),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(this(), CounterKind::Quest),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &may(you(), &copy_spell(Objects::TriggeredOn)),
            ),
        ])),
    ])
    .card()
    .creating(&[&SOLDIER]);
