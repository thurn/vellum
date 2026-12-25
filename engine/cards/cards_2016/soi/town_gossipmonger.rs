// Generated from the card store by `just card header`: notes go below the end marker.
//! Town Gossipmonger {W}
//! Creature — Human, 1/1
//!
//! {T}, Tap an untapped creature you control: Transform this creature.
//!
//! Incited Rabble
//! Creature — Human, 2/3
//!
//! This creature attacks each combat if able.
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 41f7104678bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = card_with_shape(
    Card::TownGossipmonger,
    PrintedShape::TownGossipmonger,
    &[
        Printed::TownGossipmonger.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]))
        .effect(&transform(this()))]),
        Printed::IncitedRabble.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustAttack(Objects::This),
                when: When::AsUsual,
            }),
            Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        ]),
    ],
);
