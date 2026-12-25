// Generated from the card store by `just card header`: notes go below the end marker.
//! Rile {R}
//! Sorcery
//!
//! Rile deals 1 damage to target creature you control. That creature gains trample until end of
//! turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread e78911c755d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rile
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
