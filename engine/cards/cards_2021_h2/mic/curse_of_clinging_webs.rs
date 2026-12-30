// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Clinging Webs {2}{G}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a nontoken creature enchanted player controls dies, exile it and you create a 1/2 green
//! Spider creature token with reach.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

static DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[creature(), Filter::Not(&Filter::Token)])),
)
.whose(Players::Enchanted);

pub static CARD: CardDef = Printed::CurseOfClingingWebs
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&DIES).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            create_tokens(you(), &SPIDER, 1),
        ])),
    ])
    .wordings(&[Wording::of(1).says_you_at(&[1]).joined(&[Join::And])])
    .card()
    .creating(&[&SPIDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfClingingWebs;
    const SPIDER: &str = "Spider Token";

    const CAST: Scenario = Scenario::setup()
        .interaction(&[Card::Murder])
        .hand(P0, &[CURSE, Card::Murder, Card::Murder])
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Prop::Flier,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("the enchanted player's dead creature is exiled and you get a Spider")
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::Murder),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(SPIDER, 1),
                ME.casts(Card::Murder),
                ME.targets(Prop::Flier),
                Resolve,
                stack(0),
                ME.controls(SPIDER, 1),
            ]),
        Scenario::new("a third player's creature dying gives nothing")
            .seats(3)
            .interaction(&[Card::Murder])
            .hand(P0, &[CURSE, Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P2, &[Prop::Vanilla])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::Murder),
                stack(1),
                Resolve,
                stack(0),
                ME.controls(SPIDER, 0),
            ]),
        Scenario::new("a token of the enchanted player dying gives nothing")
            .interaction(&[Card::Murder, Card::RaiseTheAlarm])
            .hand(P0, &[CURSE, Card::Murder])
            .hand(P1, &[Card::RaiseTheAlarm])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .library(P0, &[Card::Swamp; 2])
            .library(P1, &[Card::Plains; 2])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::RaiseTheAlarm),
                Resolve,
                THEM.passes(),
                ME.casts(Card::Murder),
                stack(0),
                ME.controls(SPIDER, 0),
            ]),
    ];
}
