// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh Carver {2}{B}
//! Creature — Human Wizard, 2/2
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! {1}{B}, Sacrifice another creature: Put two +1/+1 counters on this creature.
//! When this creature dies, create an X/X black Horror creature token, where X is this creature's
//! power.
// End of the generated card header.
// Provisional (unread a2aa90914f1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Flesh Carver
use vellum_card::SizedTokens;
static HORROR: CardDef = Token::HorrorToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_HORROR: SizedTokens = SizedTokens {
    player: you(),
    token: &HORROR,
    count: Amount::Fixed(1),
    size: Amount::Power(Objects::This),
};

pub static CARD: CardDef = Printed::FleshCarver
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::CreateSizedTokens(&SIZED_HORROR)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&HORROR]);
