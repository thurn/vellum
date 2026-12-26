// Generated from the card store by `just card header`: notes go below the end marker.
//! Enemy of Enlightenment {5}{B}
//! Enchantment Creature — Demon, 5/5
//!
//! Flying
//! This creature gets -1/-1 for each card in your opponents' hands.
//! At the beginning of your upkeep, each player discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnemyOfEnlightenment
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(Zone::Hand, &Players::EachOpponent, Filter::Any)),
                &Amount::Count(&cards_in(Zone::Hand, &Players::EachOpponent, Filter::Any)),
                PtSigns::Minus,
            )],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&discard(each_player(), 1)),
    ])
    .card();
