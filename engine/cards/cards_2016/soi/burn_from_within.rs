// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn from Within {X}{R}
//! Sorcery
//!
//! Burn from Within deals X damage to any target. If a creature is dealt damage this way, it loses
//! indestructible until end of turn. If that creature would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BurnFromWithin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            // `Those` are the permanents that were dealt damage, so a creature whose damage was
            // prevented keeps indestructible and can still go to the graveyard.
            if_then(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &sequence(&[
                    modify(
                        those(),
                        &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                    exile_instead_if_dies_this_turn(those()),
                ]),
            ),
        ]))])
    .card();
