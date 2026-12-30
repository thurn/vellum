// Generated from the card store by `just card header`: notes go below the end marker.
//! Nikara, Lair Scavenger {2}{B}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Partner with Yannik, Scavenging Sentinel (When this creature enters, target player may put
//! Yannik into their hand from their library, then shuffle.)
//! Menace
//! Whenever another creature you control leaves the battlefield, if it had one or more counters on
//! it, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NikaraLairScavenger
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Yannik, Scavenging Sentinel")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Yannik, Scavenging Sentinel"),
        )),
        Ability::triggered(&TRIGGER_0)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(2)
        .says_you()
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();
