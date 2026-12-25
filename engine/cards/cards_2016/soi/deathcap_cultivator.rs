// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcap Cultivator {1}{G}
//! Creature — Human Druid, 2/1
//!
//! {T}: Add {B} or {G}.
//! Delirium — This creature has deathtouch as long as there are four or more card types among cards
//! in your graveyard.
// End of the generated card header.
// Provisional (unread 3a6c96eeb00e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcapCultivator
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
