// Generated from the card store by `just card header`: notes go below the end marker.
//! Rory Williams {W}{U}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Partner with Amy Pond
//! First strike, lifelink
//! The Last Centurion — When you cast this spell from anywhere other than exile, exile it with
//! three time counters on it. It gains suspend. Then investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::{PlayKind, Subject, TriggerEvent, ZoneSet};

/// "When you cast this spell from anywhere other than exile".
const CAST_OUTSIDE_EXILE: Trigger = Trigger::of(
    TriggerEvent::PlaysFrom {
        from: ZoneSet::NOT_EXILE,
        kind: PlayKind::Spell,
    },
    Subject::This,
)
.whose(Players::You);

pub static CARD: CardDef = Printed::RoryWilliams
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Amy Pond")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Amy Pond"))),
        Ability::triggered(&CAST_OUTSIDE_EXILE)
            .on_the_stack()
            .effect(&sequence(&[
                exile(Objects::TriggeredOn),
                add_counters(those(), CounterKind::Time, 3),
                Effect::Keyword(&KeywordEffect::GainSuspend(those())),
                investigate(),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(2, "The Last Centurion")])
    .card()
    .creating(&[&CLUE]);
