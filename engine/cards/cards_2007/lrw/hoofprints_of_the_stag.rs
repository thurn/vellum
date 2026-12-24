// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoofprints of the Stag {1}{W}
//! Kindred Enchantment — Elemental
//!
//! Whenever you draw a card, you may put a hoofprint counter on this enchantment.
//! {2}{W}, Remove four hoofprint counters from this enchantment: Create a 4/4 white Elemental
//! creature token with flying. Activate only during your turn.
// End of the generated card header.
// Phase draft 90cf175994cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hoofprints of the Stag
static ELEMENTAL: CardDef = Token::ElementalTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HoofprintsOfTheStag
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&may(
            you(),
            &add_counters(this(), CounterKind::Hoofprint, 1),
        )),
        Ability::activated(Cost::of(
            mana("{2}{W}"),
            &[CostPart::remove_n(CounterKind::Hoofprint, 4)],
        ))
        .during_your_turn()
        .effect(&create_tokens(you(), &ELEMENTAL, 1)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
