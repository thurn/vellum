// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle of Hoover Dam {3}{W}
//! Enchantment
//!
//! As this enchantment enters, choose NCR or Legion.
//! • NCR — At the beginning of your end step, return target creature card with mana value 3 or less
//! from your graveyard to the battlefield with a finality counter on it.
//! • Legion — Whenever a creature you control dies, put two +1/+1 counters on target creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(creature_you_control()),
);

pub static CARD: CardDef = Printed::BattleOfHooverDam
    .anchors(&["NCR", "Legion"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }))
            .anchored(0),
        Ability::triggered(&YOUR_CREATURE_DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2))
            .anchored(1),
    ])
    .card();
