// Generated from the card store by `just card header`: notes go below the end marker.
//! Shanid, Sleepers' Scourge {1}{R}{W}{B}
//! Legendary Creature — Human Knight, 2/4
//!
//! Menace
//! Other legendary creatures you control have menace.
//! Whenever you play a legendary land or cast a legendary spell, you draw a card and you lose 1
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShanidSleepersScourge
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::PlaysFrom {
                        from: ZoneSet::ALL,
                        kind: vellum_card::PlayKind::LandOrSpell,
                    },
                    vellum_card::Subject::A(Filter::Supertypes(Supertypes::LEGENDARY)),
                )
                .whose(Players::You)
            },
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHANID: &str = Card::ShanidSleepersScourge;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("playing a legendary land draws a card and loses 1 life")
            .interaction(&[Card::Karakas])
            .battlefield(P0, &[SHANID])
            .hand(P0, &[Card::Karakas])
            .actions(&[ME.plays(Card::Karakas), stack(1), Resolve, ME.life(19)]),
        Scenario::new("playing a nonlegendary land does not trigger")
            .battlefield(P0, &[SHANID])
            .hand(P0, &[Card::Forest])
            .actions(&[ME.plays(Card::Forest), stack(0), ME.life(20)]),
    ];
}
