// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Sea Clan {2}{R}
//! Creature — Dwarf, 1/1
//!
//! {T}: Choose target attacking or blocking creature whose controller controls an Island. This
//! creature deals 2 damage to that creature at end of combat. Activate only before the end of
//! combat step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenSeaClan
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&const { during(None, TurnPoint::BeforeStep(TurnStep::EndOfCombat)) })
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                Filter::ControllerControls(&Filter::Subtype(Subtype::Island)),
            ])))
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(carried_object()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
