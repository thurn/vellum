// Generated from the card store by `just card header`: notes go below the end marker.
//! Cindervines {R}{G}
//! Enchantment
//!
//! Whenever an opponent casts a noncreature spell, this enchantment deals 1 damage to that player.
//! {1}, Sacrifice this enchantment: Destroy target artifact or enchantment. This enchantment deals
//! 2 damage to that permanent's controller.
// End of the generated card header.
// Provisional (unread 8432c4b1e689, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cindervines
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, noncreature()))
            .effect(&deal_damage_to(that_player(), 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&sequence(&[
                destroy(target()),
                deal_damage_to(controller_of(target()), 2),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Permanent)),
    ])])
    .card();
