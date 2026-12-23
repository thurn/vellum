// Generated from the card store by `just card header`: notes go below the end marker.
//! Zanarkand, Ancient Metropolis
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {G}.
//!
//! Lasting Fayth {4}{G}{G}
//! Sorcery — Adventure
//!
//! Create a 1/1 colorless Hero creature token. Put a +1/+1 counter on it for each land you control.
//! (Then exile this card. You may play the land later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::ZanarkandAncientMetropolis,
    PrintedShape::ZanarkandAncientMetropolis,
    &[
        Printed::ZanarkandAncientMetropolis.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
        Printed::LastingFayth.abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &HERO, 1),
            Effect::AddCounters {
                objects: Objects::Those,
                kind: CounterKind::PlusOne,
                count: Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
            },
        ]))]),
    ],
)
.creating(&[&HERO]);
