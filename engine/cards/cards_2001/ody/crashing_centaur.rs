// Generated from the card store by `just card header`: notes go below the end marker.
//! Crashing Centaur {4}{G}{G}
//! Creature — Centaur, 3/4
//!
//! {G}, Discard a card: This creature gains trample until end of turn.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2
//! and has shroud. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 93b40191873a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashingCentaur
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::SHROUD),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
