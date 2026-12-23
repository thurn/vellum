// Generated from the card store by `just card header`: notes go below the end marker.
//! Weapons Vendor {3}{W}
//! Creature — Human Artificer, 2/2
//!
//! When this creature enters, draw a card.
//! At the beginning of combat on your turn, if you control an Equipment, you may pay {1}. When you
//! do, attach target Equipment you control to target creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaponsVendor
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                yours(),
            ]))))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                reflexive(Condition::Did, 2),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
                TargetSpec::permanent(creature_you_control()),
            ])
            .effect(&attach(target(), nth_target(1))),
    ])
    .card();
