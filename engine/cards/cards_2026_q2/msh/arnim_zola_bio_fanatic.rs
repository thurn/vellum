// Generated from the card store by `just card header`: notes go below the end marker.
//! Arnim Zola, Bio-Fanatic {2}{B}
//! Legendary Artifact Creature — Scientist Villain, 2/3
//!
//! {3}, {T}: Create a tapped 2/1 black Villain creature token with menace. Activate only if there
//! are two or more creature cards in your graveyard. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread 262728a97889, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Arnim Zola, Bio-Fanatic
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::ArnimZolaBioFanatic
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&create_tapped_tokens(you(), &VILLAIN, 1))],
    )
    .card()
    .creating(&[&VILLAIN]);
