// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragost, Deft Gastronaut {R}{W}
//! Legendary Creature — Lobster Citizen, 2/2
//!
//! Artifacts you control are Foods in addition to their other types and have "{2}, {T}, Sacrifice
//! this artifact: You gain 3 life."
//! {1}, {T}, Sacrifice a Food: Ragost deals 3 damage to each opponent.
//! At the beginning of each end step, if you gained life this turn, untap Ragost.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagostDeftGastronaut
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Food),
                Modification::grant(0),
            ],
        }),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Food)),
            ],
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(3),
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::Untap(this())),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
