// Generated from the card store by `just card header`: notes go below the end marker.
//! Gray Slaad {2}{B}
//! Creature — Frog Horror, 4/1
//!
//! As long as there are four or more creature cards in your graveyard, this creature has menace and
//! deathtouch.
//!
//! Entropic Decay {1}{B}
//! Sorcery — Adventure
//!
//! Mill four cards. (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 84ce80019971, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GraySlaad,
    PrintedShape::GraySlaad,
    &[
        Printed::GraySlaad.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::MENACE.union(Keywords::DEATHTOUCH),
            )],
        })]),
        Printed::EntropicDecay.abilities(&[Ability::spell().effect(&mill(you(), 4))]),
    ],
);
