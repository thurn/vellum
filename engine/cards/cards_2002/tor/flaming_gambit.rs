// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaming Gambit {X}{R}
//! Instant
//!
//! Flaming Gambit deals X damage to target player or planeswalker. That player or that
//! planeswalker's controller may choose a creature they control and have Flaming Gambit deal that
//! damage to it instead.
//! Flashback {X}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FlamingGambit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            may_choose(
                Players::TargetOrController(SpecIx::new(0)),
                cards_in(
                    Zone::Battlefield,
                    &Players::TargetOrController(SpecIx::new(0)),
                    Filter::Types(Types::CREATURE),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            if_else(
                Condition::Did,
                &Effect::DealDamage {
                    to: Recipients::Permanents(those()),
                    amount: Amount::X,
                },
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{X}{R}{R}"),
        parts: &[],
    }])
    .card();
