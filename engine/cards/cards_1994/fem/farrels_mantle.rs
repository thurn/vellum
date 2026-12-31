// Generated from the card store by `just card header`: notes go below the end marker.
//! Farrel's Mantle {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks and isn't blocked, its controller may have it deal damage
//! equal to its power plus 2 to another target creature. If that player does, the attacking
//! creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKED: Trigger = Trigger::of(
    TriggerEvent::AttacksAndIsntBlocked,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::FarrelsMantle
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&UNBLOCKED)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
            ])))
            .effect(&sequence(&[
                may(
                    controller_of(that_card()),
                    &damage_from(
                        that_card(),
                        &const { Recipients::Permanents(target()) },
                        Amount::Plus(2, &Amount::Power(that_card())),
                    ),
                ),
                if_then(
                    if_you_do(),
                    &change_rule(
                        &assigns_combat_damage(Objects::TriggeredOn, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
