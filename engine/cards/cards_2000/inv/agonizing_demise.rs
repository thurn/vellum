// Generated from the card store by `just card header`: notes go below the end marker.
//! Agonizing Demise {3}{B}
//! Instant
//!
//! Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
//! Destroy target nonblack creature. It can't be regenerated. If this spell was kicked, Agonizing
//! Demise deals damage equal to that creature's power to the creature's controller.
// End of the generated card header.
// Provisional (unread 1feae6a9a79a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgonizingDemise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &Effect::DealDamage {
                    to: Recipients::Players(controller_of(target())),
                    amount: Amount::Power(target()),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::Name),
        (3, Reference::That(ReferenceNoun::Creature)),
        (4, Reference::The(ReferenceNoun::Creature)),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
