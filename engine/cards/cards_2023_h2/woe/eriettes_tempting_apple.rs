// Generated from the card store by `just card header`: notes go below the end marker.
//! Eriette's Tempting Apple {4}
//! Legendary Artifact — Food
//!
//! When Eriette's Tempting Apple enters, gain control of target creature until end of turn. Untap
//! that creature. It gains haste until end of turn.
//! {2}, {T}, Sacrifice Eriette's Tempting Apple: You gain 3 life.
//! {2}, {T}, Sacrifice Eriette's Tempting Apple: Target opponent loses 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EriettesTemptingApple
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&lose_life(target_player(), 3)),
    ])
    .card();
