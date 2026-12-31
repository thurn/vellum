// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Elemental {2}{U}
//! Creature — Elemental, 0/2
//!
//! When this creature attacks or blocks, at end of combat, sacrifice it and it deals 5 damage to
//! you.
//! {2}{U}{U}, {T}: Return target permanent that isn't enchanted to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeElemental
    .abilities(&[
        whenever_attacks(&delay_with(2, this())),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&delay_with(2, this()))
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sequence(&[
                sacrifice(carried_objects_you_control()),
                deal_damage_to(you(), 5),
            ])),
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Not(&Filter::Enchanted {
                ours: false,
            })))
            .effect(&return_to_hand(target())),
    ])
    .card();
