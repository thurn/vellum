// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolg's Company {B}{R}
//! Creature — Goblin Soldier, 2/2
//!
//! This creature has haste as long as you control another Goblin.
//! {T}, Sacrifice another Goblin: Add {B}{R}.
// End of the generated card header.
// Provisional (unread 3295a11bf87c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolgsCompany
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Goblin),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Subtype(Subtype::Goblin)),
            ]),
            &[Term::one(ManaColor::Black), Term::one(ManaColor::Red)],
        ),
    ])
    .card();
