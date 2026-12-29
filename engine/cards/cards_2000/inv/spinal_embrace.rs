// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Embrace {3}{U}{U}{B}
//! Instant
//!
//! Cast this spell only during combat.
//! Untap target creature you don't control and gain control of it. It gains haste until end of
//! turn. At the beginning of the next end step, sacrifice it. If you do, you gain life equal to its
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalEmbrace
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&Filter::Whose(&Players::You))]),
            ))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(target(), &[Modification::Control], Duration::Indefinite),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                sacrifice(carried_objects_you_control()),
                if_then(
                    if_you_do(),
                    &Effect::GainLife {
                        player: you(),
                        amount: Amount::Toughness(Objects::Sacrificed),
                    },
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMBRACE: &str = Card::SpinalEmbrace;
    const LANDS: &[&str] = &[
        Card::Island,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spinal Embrace takes an attacker, then trades it for its toughness in life")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[EMBRACE])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Flier),
                ME.casts(EMBRACE),
                ME.controls(Prop::Flier, 1),
                ME.tapped(Prop::Flier, 0),
                ME.life(20),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.life(21),
            ]),
        Scenario::new("A creature that left and returned is not sacrificed to Spinal Embrace")
            .interaction(&[Card::Cloudshift])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[EMBRACE, Card::Cloudshift])
            .battlefield(P0, LANDS)
            .permanents(P0, &[Permanent::new(Card::Plains)])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Flier),
                ME.casts(EMBRACE),
                ME.casts(Card::Cloudshift),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(Prop::Flier, 1),
                ME.life(20),
            ]),
        // Its control has no duration, so it outlasts the haste, and the sacrifice waits for the
        // next end step that comes.
        Scenario::new("Spinal Embrace keeps the creature when the turn ends before its end step")
            .interaction(&[Card::SundialOfTheInfinite])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .hand(P0, &[EMBRACE])
            .battlefield(P0, LANDS)
            .permanents(
                P0,
                &[
                    Permanent::new(Card::SundialOfTheInfinite),
                    Permanent::new(Card::Island),
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(EMBRACE),
                Resolve,
                ME.activates(Card::SundialOfTheInfinite, 0),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(Prop::Flier, 1),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.life(21),
            ]),
    ];
}
