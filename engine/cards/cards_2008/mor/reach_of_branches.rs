// Generated from the card store by `just card header`: notes go below the end marker.
//! Reach of Branches {4}{G}
//! Kindred Instant — Treefolk
//!
//! Create a 2/5 green Treefolk Shaman creature token.
//! Whenever a Forest you control enters, you may return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 94d70c144841, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Reach of Branches
static TREEFOLK_SHAMAN: CardDef = Token::TreefolkShamanToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ReachOfBranches
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &TREEFOLK_SHAMAN, 1)),
        Ability::triggered(&TRIGGER_1)
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card()
    .creating(&[&TREEFOLK_SHAMAN]);
