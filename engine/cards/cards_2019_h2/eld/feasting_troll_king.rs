// Generated from the card store by `just card header`: notes go below the end marker.
//! Feasting Troll King {2}{G}{G}{G}{G}
//! Creature — Troll Noble, 7/6
//!
//! Vigilance, trample
//! When this creature enters, if you cast it from your hand, create three Food tokens. (They're
//! artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Sacrifice three Foods: Return this card from your graveyard to the battlefield. Activate only
//! during your turn.
// End of the generated card header.
// Provisional (unread c59ed2be3ec0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FeastingTrollKing
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
            .effect(&create_tokens(you(), &FOOD, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Food),
            3,
        )]))
        .during_your_turn()
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .card()
    .creating(&[&FOOD]);
