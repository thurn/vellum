// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Processor {4}
//! Artifact
//!
//! As this artifact enters, pay any amount of life.
//! {4}, {T}: Create an X/X black Phyrexian Minion creature token, where X is the life paid as this
//! artifact entered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static MINION: CardDef = Token::PhyrexianMinionToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_MINION: SizedTokens = SizedTokens {
    player: you(),
    token: &MINION,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::EntryLifePaid(Objects::This)),
};

pub static CARD: CardDef = Printed::PhyrexianProcessor
    .abilities(&[
        Ability::replacing(&Replacement::pay_life_as_enters()),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .effect(&Effect::CreateSizedTokens(&SIZED_MINION)),
    ])
    .card()
    .creating(&[&MINION]);
