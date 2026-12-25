// Generated from the card store by `just card header`: notes go below the end marker.
//! Clattering Augur {1}{B}
//! Creature — Skeleton Shaman, 1/1
//!
//! This creature can't block.
//! When this creature enters, you draw a card and you lose 1 life.
//! {2}{B}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 5357c7e333b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClatteringAugur
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        when_enters(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))
            .says_you()
            .joined(&[vellum_card::Join::And]),
        Ability::activated(Cost::mana(mana("{2}{B}{B}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
