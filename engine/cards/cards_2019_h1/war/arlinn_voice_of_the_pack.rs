// Generated from the card store by `just card header`: notes go below the end marker.
//! Arlinn, Voice of the Pack {4}{G}{G}
//! Legendary Planeswalker — Arlinn, loyalty 7
//!
//! Each creature you control that's a Wolf or a Werewolf enters with an additional +1/+1 counter on
//! it.
//! −2: Create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Arlinn, Voice of the Pack
static WOLF: CardDef = Token::WolfToken.card();

static WOLVES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Wolf),
        Filter::Subtype(Subtype::Werewolf),
    ]),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::ArlinnVoiceOfThePack
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &WOLVES,
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &WOLF, 1)),
    ])
    .card()
    .creating(&[&WOLF]);
