// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballista Watcher {2}{R}{R}
//! Creature — Human Soldier Werewolf, 4/3
//!
//! {2}{R}, {T}: This creature deals 1 damage to any target.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Ballista Wielder
//! Creature — Werewolf, 5/5
//!
//! {2}{R}: This creature deals 1 damage to any target. A creature dealt damage this way can't block
//! this turn.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static WIELD: Effect = sequence(&[
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Fixed(1),
    },
    change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(those()),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = card_with_shape(
    Card::BallistaWatcher,
    PrintedShape::BallistaWatcher,
    &[
        Printed::BallistaWatcher.abilities(&[
            Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(1)),
            Ability::daybound(),
        ]),
        Printed::BallistaWielder.abilities(&[
            Ability::activated(Cost::mana(mana("{2}{R}")))
                .target(&TargetSpec::any_target())
                .effect(&WIELD),
            Ability::nightbound(),
        ]),
    ],
);
