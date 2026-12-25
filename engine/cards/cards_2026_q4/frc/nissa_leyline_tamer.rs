// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Leyline Tamer {3}{W}{U}{B}{R}
//! Legendary Creature — Elf Wizard, 5/5
//!
//! Deathtouch, vigilance
//! Landfall — Whenever a land you control enters, draw a card. Then if this is the first time this
//! ability has resolved this turn, reveal cards from the top of your library until you reveal a
//! creature card. Put that card onto the battlefield and the rest on the bottom of your library in
//! a random order.
// End of the generated card header.
// Provisional (unread 8449f2c8dcfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NissaLeylineTamer
    .keywords(Keywords::DEATHTOUCH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .joined(&[vellum_card::Join::StopThen, vellum_card::Join::Stop])
        .effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(1),
                ),
                &reveal_until_then(
                    you(),
                    Filter::Types(Types::CREATURE),
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                        matches: 1,
                    },
                ),
            ),
        ]))])
    .card();
