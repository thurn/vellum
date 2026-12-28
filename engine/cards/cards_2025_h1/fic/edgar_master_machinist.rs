// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, Master Machinist {2}{R}{W}
//! Legendary Creature — Human Artificer Noble, 2/4
//!
//! Once during each of your turns, you may cast an artifact spell from your graveyard. If you cast
//! a spell this way, that artifact enters tapped.
//! Tools — Whenever Edgar attacks, it gets +X/+0 until end of turn, where X is the greatest mana
//! value among artifacts you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdgarMasterMachinist
    .abilities(&[
        Ability::cast_from_graveyard_each_turn_tapped(&Filter::Types(Types::ARTIFACT)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Greatest(
                        Stat::ManaValue,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Tools")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EDGAR: &str = Card::EdgarMasterMachinist;
    /// An artifact creature for {0}, and a creature that is no artifact.
    const ROBOT: &str = Prop::ColorlessCreature;
    const PLAIN: &str = Prop::Vanilla;
    /// A spell in hand, so that its controller always has something to decide.
    const OTHER: &str = Prop::FlashCreature;

    const BASE: Scenario = Scenario::setup()
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("an artifact cast from the graveyard enters tapped, once a turn")
            .battlefield(P0, &[EDGAR])
            .hand(P0, &[OTHER])
            .graveyard(P0, &[ROBOT, ROBOT])
            .actions(&[
                ME.casts(ROBOT),
                Resolve,
                ME.controls(ROBOT, 1),
                ME.tapped(ROBOT, 1),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: ROBOT,
                    available: false,
                }),
            ]),
        BASE.titled("an artifact cast from the hand enters untapped")
            .battlefield(P0, &[EDGAR])
            .hand(P0, &[ROBOT, OTHER])
            .actions(&[ME.casts(ROBOT), Resolve, ME.tapped(ROBOT, 0)]),
        BASE.titled("a creature that is no artifact stays in the graveyard")
            .battlefield(P0, &[EDGAR, Card::Island, Card::Island, Card::Swamp])
            .hand(P0, &[OTHER])
            .graveyard(P0, &[PLAIN])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Graveyard,
                card: PLAIN,
                available: false,
            })]),
    ];
}
