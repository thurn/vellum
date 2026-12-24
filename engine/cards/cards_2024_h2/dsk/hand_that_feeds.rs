// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand That Feeds {1}{R}
//! Creature — Mutant, 2/2
//!
//! Delirium — Whenever this creature attacks while there are four or more card types among cards in
//! your graveyard, it gets +2/+0 and gains menace until end of turn. (It can't be blocked except by
//! two or more creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::HandThatFeeds
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Trigger::ATTACKS.while_(&DELIRIUM).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::MENACE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
