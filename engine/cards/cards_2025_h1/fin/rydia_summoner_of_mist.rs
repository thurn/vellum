// Generated from the card store by `just card header`: notes go below the end marker.
//! Rydia, Summoner of Mist {R}{G}
//! Legendary Creature — Human Shaman, 1/2
//!
//! Landfall — Whenever a land you control enters, you may discard a card. If you do, draw a card.
//! Summon — {X}, {T}: Return target Saga card with mana value X from your graveyard to the
//! battlefield with a finality counter on it. It gains haste until end of turn. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RydiaSummonerOfMist
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Subtype(Subtype::Saga),
                Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Summon")])
    .card();
