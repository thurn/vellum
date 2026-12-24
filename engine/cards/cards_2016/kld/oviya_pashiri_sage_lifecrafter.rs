// Generated from the card store by `just card header`: notes go below the end marker.
//! Oviya Pashiri, Sage Lifecrafter {G}
//! Legendary Creature — Human Artificer, 1/2
//!
//! {2}{G}, {T}: Create a 1/1 colorless Servo artifact creature token.
//! {4}{G}, {T}: Create an X/X colorless Construct artifact creature token, where X is the number of
//! creatures you control.
// End of the generated card header.
// Provisional (unread 2ac3e54bd695, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oviya Pashiri, Sage Lifecrafter
use vellum_card::SizedTokens;
static SERVO: CardDef = Token::ServoToken.card();
static CONSTRUCT: CardDef = Token::ConstructTokenCXX
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_CONSTRUCT: SizedTokens = SizedTokens {
    player: you(),
    token: &CONSTRUCT,
    count: Amount::Fixed(1),
    size: Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))),
};

pub static CARD: CardDef = Printed::OviyaPashiriSageLifecrafter
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SERVO,
            1,
        )),
        Ability::activated(Cost::of(mana("{4}{G}"), &[CostPart::TAP]))
            .where_x()
            .effect(&Effect::CreateSizedTokens(&SIZED_CONSTRUCT)),
    ])
    .card()
    .creating(&[&SERVO, &CONSTRUCT]);
