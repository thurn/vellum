// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Hallcreeper {1}{U}
//! Enchantment Creature — Horror, 1/1
//!
//! This creature can't be blocked.
//! Whenever this creature deals combat damage to a player, choose one that hasn't been chosen —
//! • Put two +1/+1 counters on this creature.
//! • Draw a card.
//! • This creature becomes a copy of another target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOICES: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN,
    &[
        Mode::new(&add_counters(this(), CounterKind::PlusOne, 2), &[]),
        Mode::new(&draw(you(), 1), &[]),
        Mode::new(
            &become_copy(this(), target(), Duration::Indefinite),
            &[TargetSpec::permanent(creature_you_control()).other()],
        ),
    ],
);

pub static CARD: CardDef = Printed::SilentHallcreeper
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).choosing(&CHOICES),
    ])
    .card();
