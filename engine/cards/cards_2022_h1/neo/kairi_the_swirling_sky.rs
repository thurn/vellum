// Generated from the card store by `just card header`: notes go below the end marker.
//! Kairi, the Swirling Sky {4}{U}{U}
//! Legendary Creature — Dragon Spirit, 6/6
//!
//! Flying, ward {3}
//! When Kairi dies, choose one —
//! • Return any number of target nonland permanents with total mana value 6 or less to their
//! owners' hands.
//! • Mill six cards, then return up to two instant and/or sorcery cards from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::KairiTheSwirlingSky
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(&Trigger::DIES).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .total_at_most(Stat::ManaValue, &Amount::Fixed(6))],
            ),
            Mode::new(
                &sequence(&[
                    mill(you(), 6),
                    sequence(&[
                        Effect::ChooseCards {
                            player: you(),
                            among: cards_in(
                                Zone::Graveyard,
                                &you(),
                                Filter::AnyOf(&[
                                    Filter::Types(Types::INSTANT),
                                    Filter::Types(Types::SORCERY),
                                ]),
                            ),
                            count: Amount::Fixed(2),
                            limit: PickLimit::UpTo,
                            prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                        },
                        return_to_hand(those()),
                    ]),
                ]),
                &[],
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KAIRI: &str = Card::KairiTheSwirlingSky;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kairi returns permanents with total mana value 5 and leaves the fourth")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[KAIRI, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(
                P1,
                &[
                    Prop::ColorlessCreature,
                    Prop::Vanilla,
                    Prop::Flier,
                    Prop::ColorlessCreature,
                ],
            )
            .hand(P0, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(KAIRI),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.target_count(3),
                ME.targets(Prop::ColorlessCreature),
                ME.targets(Prop::Flier),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Hand, Prop::ColorlessCreature, 1),
                THEM.has(Zone::Hand, Prop::Flier, 1),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.controls(Prop::ColorlessCreature, 1),
            ]),
        Scenario::new("Kairi dying returns two permanents with total mana value four")
            .interaction(&[Card::Memnite, Card::AbbeyGriffin, Card::DoomBlade])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::KairiTheSwirlingSky,
                    Card::Memnite,
                    Card::AbbeyGriffin,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DoomBlade),
                Action::choose(P0, DecisionKind::Target, Card::KairiTheSwirlingSky),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                Action::choose(P0, DecisionKind::Target, Card::AbbeyGriffin),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Abbey Griffin"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Memnite"),
                    count: 1,
                }),
            ]),
        Scenario::new("Kairi dying returns one permanent with mana value six")
            .interaction(&[Card::ColossalDreadmaw, Card::DoomBlade])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::KairiTheSwirlingSky,
                    Card::ColossalDreadmaw,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DoomBlade),
                Action::choose(P0, DecisionKind::Target, Card::KairiTheSwirlingSky),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Colossal Dreadmaw"),
                    count: 1,
                }),
            ]),
    ];
}
