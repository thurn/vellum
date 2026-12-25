// Generated from the card store by `just card header`: notes go below the end marker.
//! Be'lakor, the Dark Master {3}{U}{B}{R}
//! Legendary Creature — Demon Noble, 6/5
//!
//! Flying
//! Prince of Chaos — When Be'lakor enters, you draw X cards and you lose X life, where X is the
//! number of Demons you control.
//! Lord of Torment — Whenever another Demon you control enters, it deals damage equal to its power
//! to any target.
// End of the generated card header.
// Provisional (unread 79cabade2895, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Demon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BelakorTheDarkMaster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Demon),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Demon),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                that_card(),
                &Recipients::target(SpecIx::new(0)),
                Amount::Power(that_card()),
            )),
    ])
    .wordings(&[
        Wording::of(0).says_you().joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Prince of Chaos"),
        FlavorWord::new(1, "Lord of Torment"),
    ])
    .card();
