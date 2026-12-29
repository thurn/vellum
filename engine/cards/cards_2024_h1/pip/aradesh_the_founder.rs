// Generated from the card store by `just card header`: notes go below the end marker.
//! Aradesh, the Founder {2}{W}
//! Legendary Creature — Human Soldier, 1/4
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! Whenever a creature you control attacks, if it enlisted a creature this combat, the creature
//! that attacked gains double strike until end of turn. If that creature's power is 4 or greater,
//! draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(creature_you_control()),
);

pub static CARD: CardDef = Printed::AradeshTheFounder
    .abilities(&[
        Ability::enlist(),
        Ability::triggered(&ATTACKS)
            .only_if(&Condition::Is(that_card(), Filter::EnlistedThisCombat))
            .effect(&sequence(&[
                modify(
                    that_card(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Compare(
                        Amount::Power(that_card()),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ),
                    &draw(you(), 1),
                ),
            ])),
    ])
    .card();
