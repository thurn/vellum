// Generated from the card store by `just card header`: notes go below the end marker.
//! Isperia the Inscrutable {1}{W}{W}{U}{U}
//! Legendary Creature — Sphinx, 3/6
//!
//! Flying
//! Whenever Isperia deals combat damage to a player, choose a card name. That player reveals their
//! hand. If a card with the chosen name is revealed this way, search your library for a creature
//! card with flying, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANY: Filter = Filter::Any;

pub static CARD: CardDef = Printed::IsperiaTheInscrutable
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose_name_among(you(), &ANY),
            reveal(hand_of(&that_player())),
            if_then(
                Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Hand,
                        &that_player(),
                        Filter::Chosen(ChosenKind::CardName),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FLYING),
                    ]),
                    Found::RevealToHand,
                ),
            ),
        ])),
    ])
    .card();
