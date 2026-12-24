// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Mountain Chocobo {3}{R}
//! Sorcery
//!
//! Search your library for a Mountain card, reveal it, put it into your hand, then shuffle. Create
//! a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0
//! until end of turn."
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a land you control enters, this token gets +1/+0 until end of turn."
static BIRD: CardDef = Token::BirdTokenG
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

pub static CARD: CardDef = Printed::CallTheMountainChocobo
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::Subtype(Subtype::Mountain),
            Found::RevealToHand,
        ),
        create_tokens(you(), &BIRD, 1),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BIRD]);
