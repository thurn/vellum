// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Initiate {1}{B}
//! Creature — Human Warlock, 2/1
//!
//! Discard a card: This creature gains lifelink until end of turn.
//! Threshold — This creature gets +1/+2 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread ed0a7c65b867, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalInitiate
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
