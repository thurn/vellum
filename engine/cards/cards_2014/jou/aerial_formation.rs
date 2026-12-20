// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Formation {U}
//! Instant
//!
//! Strive — This spell costs {2}{U} more to cast for each target beyond the first.
//! Any number of target creatures each get +1/+1 and gain flying until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialFormation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{U}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORMATION: &str = Card::AerialFormation;

    const TWO_TARGETS: Scenario = Scenario::setup().hand(P0, &[FORMATION]).battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Prop::Vanilla,
            Prop::GreenCreature,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aerial Formation with one target gives +1/+1 and flying until end of turn")
            .hand(P0, &[FORMATION])
            .battlefield(P0, &[Card::Island, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(FORMATION),
                ME.target_count(1),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Aerial Formation with two targets costs {2}{U}{U}")
            .hand(P0, &[FORMATION])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .actions(&[
                ME.casts(FORMATION),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 4),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                ME.pt(Prop::GreenCreature, 3, 3),
            ]),
        Scenario::new("Aerial Formation with zero targets costs {U}")
            .hand(P0, &[FORMATION])
            .battlefield(P0, &[Card::Island, Card::Island, Prop::Vanilla])
            .actions(&[
                ME.casts(FORMATION),
                ME.target_count(0),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Aerial Formation cast for free still pays {2}{U} for a second target")
            .interaction(&[Card::Omniscience])
            .hand(P0, &[FORMATION])
            .battlefield(
                P0,
                &[
                    Card::Omniscience,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: FORMATION,
                    face: FaceIx::FRONT,
                    costs: Castings::FREE,
                },
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 3),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                ME.pt(Prop::GreenCreature, 3, 3),
            ]),
        TWO_TARGETS
            .titled("Aerial Formation still boosts its remaining legal target")
            .interaction(&[Card::Unsummon])
            .hand(P1, &[Card::Unsummon])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(FORMATION),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                THEM.casts(Card::Unsummon),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.pt(Prop::GreenCreature, 3, 3),
            ]),
        TWO_TARGETS
            .titled("Chalice on one counters Aerial Formation even when it costs four")
            .interaction(&[Card::ChaliceOfTheVoid])
            .permanents(
                P1,
                &[Permanent::new(Card::ChaliceOfTheVoid).counters(CounterKind::Charge, 1)],
            )
            .actions(&[
                ME.casts(FORMATION),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Island, 4),
                stack(2),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, FORMATION, 1),
                ME.pt(Prop::Vanilla, 2, 1),
                ME.pt(Prop::GreenCreature, 2, 2),
            ]),
        TWO_TARGETS
            .titled("Fork keeps two targets for Aerial Formation and changes one")
            .interaction(&[Card::Fork])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Prop::Flier])
            .hand(P1, &[Card::Fork])
            .actions(&[
                ME.casts(FORMATION),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::GreenCreature),
                THEM.casts(Card::Fork),
                Resolve,
                THEM.targets(Prop::Vanilla),
                THEM.targets(Prop::Flier),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                ME.pt(Prop::GreenCreature, 2, 2),
                THEM.pt(Prop::Flier, 4, 2),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 3),
                ME.pt(Prop::GreenCreature, 3, 3),
            ]),
    ];
}
