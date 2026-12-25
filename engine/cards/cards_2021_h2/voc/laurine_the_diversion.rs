// Generated from the card store by `just card header`: notes go below the end marker.
//! Laurine, the Diversion {2}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! Partner with Kamber, the Plunderer (When this creature enters, target player may put Kamber into
//! their hand from their library, then shuffle.)
//! First strike
//! {2}, Sacrifice an artifact or creature: Goad target creature. (Until your next turn, that
//! creature attacks each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (unread 1f0ca9dc9e10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaurineTheDiversion
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Kamber, the Plunderer")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Kamber, the Plunderer"),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]))],
        ))
        .target(&TargetSpec::creature())
        .effect(&goad(target())),
    ])
    .card();
