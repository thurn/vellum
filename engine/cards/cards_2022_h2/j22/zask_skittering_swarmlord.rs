// Generated from the card store by `just card header`: notes go below the end marker.
//! Zask, Skittering Swarmlord {3}{G}{G}
//! Legendary Creature — Insect, 5/5
//!
//! You may play lands and cast Insect spells from your graveyard.
//! Whenever another Insect you control dies, put it on the bottom of its owner's library, then mill
//! two cards. (Put the top two cards of your library into your graveyard.)
//! {1}{B/G}: Target Insect gets +1/+0 and gains deathtouch until end of turn. ({B/G} can be paid
//! with either {B} or {G}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_OTHER_INSECT_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Insect),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ZaskSkitteringSwarmlord
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyard {
                spells: Filter::Subtype(Subtype::Insect),
                parts: &[],
                enters_with: None,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::triggered(&YOUR_OTHER_INSECT_DIES).effect(&sequence(&[
            put_into_library(
                Objects::TriggeredOnIn(Zone::Graveyard),
                LibraryPosition::Bottom,
            ),
            mill(you(), 2),
        ])),
        Ability::activated(Cost::mana(mana("{1}{B/G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Insect),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
