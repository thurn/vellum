// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Heretic {2}{R}
//! Creature — Lizard, 1/3
//!
//! {1}{R}, {T}: Destroy target artifact. This creature deals damage to that artifact's controller
//! equal to the artifact's mana value.
// End of the generated card header.
// Provisional (unread cf88d4166a2d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoHeretic
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .recipient_first()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                destroy(target()),
                Effect::DealDamage {
                    to: Recipients::Players(controller_of(target())),
                    amount: Amount::ManaValue(target()),
                },
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Artifact)),
        (2, Reference::The(ReferenceNoun::Artifact)),
    ])])
    .card();
