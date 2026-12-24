// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadwing Scavenger {1}{U}{B}
//! Creature — Nightmare Bird, 2/2
//!
//! Flying
//! Whenever this creature enters or attacks, draw a card, then discard a card.
//! Threshold — This creature gets +1/+1 and has deathtouch as long as there are seven or more cards
//! in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[draw(you(), 1), discard(you(), 1)]);

pub static CARD: CardDef = Printed::DreadwingScavenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();

