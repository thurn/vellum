// Generated from the card store by `just card header`: notes go below the end marker.
//! The Aetherspark {4}
//! Legendary Artifact Planeswalker — Equipment, loyalty 4
//!
//! As long as The Aetherspark is attached to a creature, The Aetherspark can't be attacked and has
//! "Whenever equipped creature deals combat damage during your turn, put that many loyalty counters
//! on The Aetherspark."
//! +1: Attach The Aetherspark to up to one target creature you control. Put a +1/+1 counter on that
//! creature.
//! −5: Draw two cards.
//! −10: Add ten mana of any one color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACHED: Condition = Condition::Is(Objects::AttachedTo, creature());

pub static CARD: CardDef = Printed::TheAetherspark
    .abilities(&[
        Ability::rule_change(&CANT_BE_ATTACKED).only_if(&ATTACHED),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(ATTACHED),
            modifications: &[Modification::grant(0)],
        }),
        Ability::loyalty(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), yours()]),
            ))
            .effect(&sequence(&[
                attach(this(), target()),
                add_counters(target(), CounterKind::PlusOne, 1),
            ])),
        Ability::loyalty(-5).effect(&draw(you(), 2)),
        Ability::loyalty(-10).effect(&add_mana_of_one_color(you(), Amount::Fixed(10))),
    ])
    .grants(&[Ability::triggered(&Trigger::deals_combat_damage(
        vellum_card::Subject::AttachedTo,
    ))
    .triggers_while(&Condition::TurnOf(Players::You))
    .effect(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::Loyalty,
        count: Amount::Carried,
    })])
    .card();
