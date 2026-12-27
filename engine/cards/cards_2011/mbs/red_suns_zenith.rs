// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Sun's Zenith {X}{R}
//! Sorcery
//!
//! Red Sun's Zenith deals X damage to any target. If a creature dealt damage this way would die
//! this turn, exile it instead. Shuffle Red Sun's Zenith into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RedSunsZenith
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            if_then(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &exile_instead_if_dies_this_turn(those()),
            ),
            shuffle_into(Players::OwnerOf(this()), this()),
        ]))])
    .card();
