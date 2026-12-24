// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Decay {1}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Glorious Decay deals 4 damage to target creature with flying.
//! • Exile target card from a graveyard. Draw a card.
// End of the generated card header.
// Provisional (unread 98ff8ebbaab5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousDecay
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )],
        ),
        Mode::new(
            &sequence(&[exile(target()), draw(you(), 1)]),
            &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
        ),
    ]))])
    .card();
