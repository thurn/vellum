// Generated from the card store by `just card header`: notes go below the end marker.
//! Inventors' Fair
//! Legendary Land
//!
//! At the beginning of your upkeep, if you control three or more artifacts, you gain 1 life.
//! {T}: Add {C}.
//! {4}, {T}, Sacrifice Inventors' Fair: Search your library for an artifact card, reveal it, put it
//! into your hand, then shuffle. Activate only if you control three or more artifacts.
// End of the generated card header.
// Provisional (unread ea89fda55cd2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InventorsFair
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&search(
                you(),
                Filter::Types(Types::ARTIFACT),
                Found::RevealToHand,
            )),
    ])
    .card();
