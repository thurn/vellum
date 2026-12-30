// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartographer's Hawk {1}{W}
//! Creature — Bird, 2/1
//!
//! Flying
//! When this creature deals combat damage to a player who controls more lands than you, return it
//! to its owner's hand. If you do, you may search your library for a Plains card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));
const DAMAGED_PLAYER_HAS_MORE_LANDS: Condition = Condition::Compare(
    Amount::Most(that_player(), &YOUR_LANDS),
    Comparison::MoreThan,
    YOUR_LANDS,
);

pub static CARD: CardDef = Printed::CartographersHawk
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .triggers_while(&DAMAGED_PLAYER_HAS_MORE_LANDS)
            .effect(&sequence(&[
                return_to_hand(this()),
                if_then(
                    Condition::Did,
                    &may(
                        you(),
                        &search(
                            you(),
                            Filter::Subtype(Subtype::Plains),
                            Found::OntoBattlefieldTapped,
                        ),
                    ),
                ),
            ])),
    ])
    .card();
