// Generated from the card store by `just card header`: notes go below the end marker.
//! Protocol Knight {3}{U}
//! Creature — Human Knight, 3/4
//!
//! When this creature enters, tap target creature an opponent controls. Put a stun counter on that
//! creature if you control another Knight. (If a permanent with a stun counter would become
//! untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtocolKnight
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Knight),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ])))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &add_counters(target(), CounterKind::Stun, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
