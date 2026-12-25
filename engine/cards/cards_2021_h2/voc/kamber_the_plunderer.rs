// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamber, the Plunderer {3}{B}
//! Legendary Creature — Vampire Rogue, 3/4
//!
//! Partner with Laurine, the Diversion (When this creature enters, target player may put Laurine
//! into their hand from their library, then shuffle.)
//! Lifelink
//! Whenever a creature an opponent controls dies, you gain 1 life and create a Blood token. (It's
//! an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 162e9a6cc201, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::KamberThePlunderer
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Laurine, the Diversion")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Laurine, the Diversion"),
        )),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            gain_life(you(), 1),
            create_tokens(you(), &BLOOD, 1),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card()
    .creating(&[&BLOOD]);
