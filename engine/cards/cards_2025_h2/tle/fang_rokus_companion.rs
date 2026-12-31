// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang, Roku's Companion {3}{R}{R}
//! Legendary Creature — Dragon, 4/4
//!
//! Flying
//! Whenever Fang attacks, another target legendary creature you control gets +X/+0 until end of
//! turn, where X is Fang's power.
//! When Fang dies, if he wasn't a Spirit, return this card to the battlefield under your control.
//! He's a Spirit in addition to his other types.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The Spirit he returns as, under the control of the player who last controlled him.
static RETURNED: PutOnto = PutOnto {
    changed: &[Modification::AddSubtype(Subtype::Spirit)],
    ..onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You)
};

pub static CARD: CardDef = Printed::FangRokusCompanion
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                Filter::Subtype(Subtype::Spirit),
            )))
            .effect(&put_onto_battlefield(&RETURNED)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::Name)]),
        Wording::of(1).refers(&[(2, Reference::Name)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANG: &str = Card::FangRokusCompanion;
    const MURDER: &str = Card::Murder;
    const TREASON: &str = Card::ActOfTreason;
    const CREMATE: &str = Card::Cremate;

    const YUE: &str = Card::PrincessYue;

    pub const SCENARIOS: &[Scenario] = &[
        // The one legendary creature beside him is the only target, so nothing is asked.
        Scenario::new("Fang gives his power to another legendary creature of yours")
            .interaction(&[YUE])
            .battlefield(P0, &[FANG, YUE, Prop::Vanilla])
            .battlefield(P1, &[YUE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(FANG),
                ME.done_attacking(),
                stack(1),
                Resolve,
                ME.pt(YUE, 7, 2),
                ME.pt(FANG, 4, 4),
                THEM.pt(YUE, 3, 2),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Fang returns as a Spirit, and as a Spirit he doesn't return again")
            .interaction(&[MURDER])
            .battlefield(
                P0,
                &[
                    FANG,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[MURDER, MURDER])
            .actions(&[
                ME.casts(MURDER),
                Resolve,
                ME.has(Zone::Graveyard, FANG, 1),
                stack(1),
                Resolve,
                ME.controls(FANG, 1),
                ME.has_subtype(FANG, Subtype::Spirit, true),
                ME.has_subtype(FANG, Subtype::Dragon, true),
                ME.casts(MURDER),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, FANG, 1),
                ME.controls(FANG, 0),
            ]),
        Scenario::new("Fang returns to the player who controlled him as he died, not his owner")
            .interaction(&[MURDER, TREASON])
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P2, &[FANG])
            .hand(P0, &[MURDER, TREASON])
            .actions(&[
                ME.casts(TREASON),
                Resolve,
                ME.controls(FANG, 1),
                ME.casts(MURDER),
                Resolve,
                Player(P2).has(Zone::Graveyard, FANG, 1),
                Resolve,
                ME.controls(FANG, 1),
                Player(P2).controls(FANG, 0),
                ME.has_subtype(FANG, Subtype::Spirit, true),
                // Control doesn't end with the turn, as the effect that took him did.
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(FANG, 1),
            ]),
        Scenario::new("Fang stays gone if his card left the graveyard first")
            .interaction(&[MURDER, CREMATE])
            .battlefield(
                P0,
                &[FANG, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .hand(P0, &[MURDER, CREMATE])
            .actions(&[
                ME.casts(MURDER),
                Resolve,
                stack(1),
                ME.casts(CREMATE),
                ME.targets(FANG),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Exile, FANG, 1),
                ME.controls(FANG, 0),
            ]),
        Scenario::new("Tormod's Crypt exiling Fang in response stops Fang returning")
            .interaction(&[Card::Murder, Card::TormodsCrypt])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::FangRokusCompanion,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::TormodsCrypt,
                ],
            )
            .hand(P0, &[Card::Murder])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Murder),
                Action::pass(P0),
                Action::activate(P0, Card::TormodsCrypt, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::FangRokusCompanion,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::FangRokusCompanion),
                    count: 1,
                }),
            ]),
    ];
}
