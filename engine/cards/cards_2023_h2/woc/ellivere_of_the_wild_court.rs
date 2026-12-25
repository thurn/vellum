// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellivere of the Wild Court {2}{G}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! Whenever Ellivere enters or attacks, create a Virtuous Role token attached to another target
//! creature you control. (If you control another Role on it, put that one into the graveyard.
//! Enchanted creature gets +1/+1 for each enchantment you control.)
//! Whenever an enchanted creature you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 1fff85bb3d2a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{VIRTUOUS_ROLE, create_role};
use vellum_card::{Dealing, DealtTo, Subject};
static PAIRED_EFFECT_0: Effect = Effect::Keyword(&create_role(&VIRTUOUS_ROLE, target()));

pub static CARD: CardDef = Printed::EllivereOfTheWildCourt
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Enchanted { ours: false },
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&VIRTUOUS_ROLE]);
