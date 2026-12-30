// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhoda, Geist Avenger {3}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Partner with Timin, Youthful Geist (When this creature enters, target player may put Timin into
//! their hand from their library, then shuffle.)
//! Vigilance
//! Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an
//! attacker, put a +1/+1 counter on Rhoda.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPOSING_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef =
    Printed::RhodaGeistAvenger
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            Ability::commander_keyword(CommanderKeyword::PartnerWith("Timin, Youthful Geist")),
            partner_with_trigger(&may(
                target_player(),
                &partner_with_search("Timin, Youthful Geist"),
            )),
            Ability::triggered(
                &const {
                    Trigger::becomes_tapped_not_attacking(vellum_card::Subject::A(
                        OPPOSING_CREATURE,
                    ))
                },
            )
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
