// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper of Night {5}{B}{B}
//! Creature — Specter, 4/5
//!
//! Whenever this creature attacks, if defending player has two or fewer cards in hand, it gains
//! flying until end of turn.
//!
//! Harvest Fear {3}{B}
//! Sorcery — Adventure
//!
//! Target opponent discards two cards. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ReaperOfNight,
    PrintedShape::ReaperOfNight,
    &[
        Printed::ReaperOfNight.abilities(&[Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Hand,
                    &Players::DefendingPlayer,
                    Filter::Any,
                )),
                Comparison::AtMost,
                Amount::Fixed(2),
            ))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ))]),
        Printed::HarvestFear.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 2))]),
    ],
);
