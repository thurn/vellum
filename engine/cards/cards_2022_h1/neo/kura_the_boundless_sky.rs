// Generated from the card store by `just card header`: notes go below the end marker.
//! Kura, the Boundless Sky {3}{G}{G}
//! Legendary Creature — Dragon Spirit, 4/4
//!
//! Flying, deathtouch
//! When Kura dies, choose one —
//! • Search your library for up to three land cards, reveal them, put them into your hand, then
//! shuffle.
//! • Create an X/X green Spirit creature token, where X is the number of lands you control.
// End of the generated card header.
// Provisional (unread 575818aab3a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kura, the Boundless Sky
use vellum_card::SizedTokens;
static SPIRIT: CardDef = Token::SpiritTokenGXX
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_SPIRIT: SizedTokens = SizedTokens {
    player: you(),
    token: &SPIRIT,
    count: Amount::Fixed(1),
    size: Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ]))),
};

pub static CARD: CardDef = Printed::KuraTheBoundlessSky
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::Search {
                    player: Players::You,
                    filter: Filter::Types(Types::LAND),
                    count: Amount::Fixed(3),
                    found: Found::RevealToHand,
                },
                &[],
            ),
            Mode::new(&Effect::CreateSizedTokens(&SIZED_SPIRIT), &[]),
        ]))
        .where_x()])
    .card()
    .creating(&[&SPIRIT]);
