// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobgoblin Bandit Lord {1}{R}{R}
//! Creature — Goblin Rogue, 2/3
//!
//! Other Goblins you control get +1/+1.
//! {R}, {T}: This creature deals damage equal to the number of Goblins that entered the battlefield
//! under your control this turn to any target.
// End of the generated card header.
// Provisional (unread 0da0d22a2442, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HobgoblinBanditLord
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Subtype(Subtype::Goblin)),
                    Span::ThisTurn,
                ),
            }),
    ])
    .card();
