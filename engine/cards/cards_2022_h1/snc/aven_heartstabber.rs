// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Heartstabber {U}{B}
//! Creature — Bird Assassin, 1/1
//!
//! Flying
//! As long as there are five or more mana values among cards in your graveyard, this creature gets
//! +2/+2 and has deathtouch.
//! When this creature dies, mill two cards, then draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as there are five or more mana values among cards in your graveyard".
const FIVE_MANA_VALUES: Condition = Condition::Compare(
    Amount::Distinct(Quality::ManaValue, &graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::AvenHeartstabber
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(FIVE_MANA_VALUES),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[mill(you(), 2), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
