// Generated from the card store by `just card header`: notes go below the end marker.
//! Crater Elemental {2}{R}
//! Creature — Elemental, 0/6
//!
//! {R}, {T}, Sacrifice this creature: It deals 4 damage to target creature.
//! Formidable — {2}{R}: This creature has base power 8 until end of turn. Activate only if
//! creatures you control have total power 8 or greater.
// End of the generated card header.
// Provisional (unread dad3b5c1f8f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CraterElemental
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .only_if(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&modify(
                this(),
                &[Modification::SetBasePower(&Amount::Fixed(8))],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Formidable")])
    .card();
