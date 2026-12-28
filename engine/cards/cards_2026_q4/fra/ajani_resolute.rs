// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Resolute {1}{W}
//! Legendary Planeswalker — Ajani, loyalty 2
//!
//! Whenever you gain life, put a loyalty counter on Ajani.
//! 0: You gain 1 life.
//! −4: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with "Whenever you
//! gain life, put a +1/+1 counter on this token."
//! −10: You get an emblem with "Creatures you control get +2/+2."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EMBLEM: CardDef = card(
    "Ajani Resolute Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])],
);

static PRIDEMATE: CardDef = Token::AjanisPridemate
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            Objects::This,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

pub static CARD: CardDef = Printed::AjaniResolute
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::Loyalty,
            1,
        )),
        Ability::activated(Cost::loyalty(0)).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::loyalty(-4)).effect(&create_tokens(you(), &PRIDEMATE, 1)),
        Ability::activated(Cost::loyalty(-10)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&PRIDEMATE, &EMBLEM]);
