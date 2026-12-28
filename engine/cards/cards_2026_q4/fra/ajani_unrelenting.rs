// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Unrelenting {4}{R}{R}
//! Legendary Planeswalker — Ajani, loyalty 5
//!
//! Whenever you activate a loyalty ability, create a 2/2 colorless Wizard Soldier creature token
//! named Cadet.
//! +1: Creatures you control get +1/+0 and gain haste until end of turn.
//! −2: Discard your hand, then draw a card for each creature you control.
//! −3: Ajani deals 4 damage to each creature except for tokens you control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CADET: CardDef = unprinted_token(
    "Cadet",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Wizard, Subtype::Soldier]),
    Colors::NONE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef =
    Printed::AjaniUnrelenting
        .abilities(&[
            Ability::triggered(&Trigger::activates_loyalty(you(), Filter::Any))
                .effect(&create_tokens(you(), &CADET, 1)),
            Ability::activated(Cost::loyalty(1)).effect(&modify(
                permanents(Filter::All(&[creature(), yours()])),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            )),
            Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[creature(), yours()]))),
                },
            ])),
            Ability::activated(Cost::loyalty(-3)).effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::All(&[Filter::Token, Filter::Whose(&Players::You)])),
                ]))),
                amount: Amount::Fixed(4),
            }),
        ])
        .wordings(&[Wording::of(2).joined(&[Join::Then])])
        .card()
        .creating(&[&CADET]);
