// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Tap {U}
//! Sorcery
//!
//! Tap target untapped creature you control. If you do, add an amount of {C} equal to that
//! creature's mana value.
// End of the generated card header.
// Provisional (unread 2bdc35d770db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnergyTap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Did,
                &add_mana_of_kind(you(), ManaColor::Colorless, Amount::ManaValue(target())),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
