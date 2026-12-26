// Generated from the card store by `just card header`: notes go below the end marker.
//! Kappa Tech-Wrecker {1}{G}
//! Creature — Turtle Ninja, 1/3
//!
//! Ninjutsu {1}{G}
//! This creature enters with a deathtouch counter on it.
//! Whenever this creature deals combat damage to a player, you may remove a deathtouch counter from
//! it. When you do, exile target artifact or enchantment that player controls.
// End of the generated card header.
// Provisional (unread 5f5670e8fd31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KappaTechWrecker
    .abilities(&[
        Ability::ninjutsu(mana("{1}{G}")),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Deathtouch,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::Deathtouch, 1)),
            reflexive(Condition::Did, 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&exile(target())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
