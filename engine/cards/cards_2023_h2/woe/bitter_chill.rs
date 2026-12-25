// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Chill {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
//! When this Aura is put into a graveyard from the battlefield, you may pay {1}. If you do, scry 1,
//! then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterChill
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &sequence(&[scry(you(), 1), draw(you(), 1)])),
        ])),
    ])
    .card();
