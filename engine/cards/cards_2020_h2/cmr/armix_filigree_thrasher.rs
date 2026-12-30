// Generated from the card store by `just card header`: notes go below the end marker.
//! Armix, Filigree Thrasher {2}{B}
//! Legendary Artifact Creature — Golem, 3/2
//!
//! Whenever Armix attacks, you may discard a card. When you do, target creature defending player
//! controls gets -X/-X until end of turn, where X is the number of artifacts you control plus the
//! number of artifact cards in your graveyard.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The artifacts you control plus the artifact cards in your graveyard.
const X: Amount = Amount::Sum(
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ]))),
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::ARTIFACT),
    )),
);

pub static CARD: CardDef = Printed::ArmixFiligreeThrasher
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                may(you(), &discard(you(), 1)),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(&X, &X)],
                Duration::EndOfTurn,
            ))
            .where_x(),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARMIX: &str = Card::ArmixFiligreeThrasher;
    const SCIMITAR: &str = Prop::Equipment;
    const HOLE: &str = Prop::Artifact;
    const ELK: &str = Prop::Vanilla;

    const BIG_ELK: &[Permanent] = &[Permanent::new(ELK).counters(CounterKind::PlusOne, 5)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("X counts your artifacts and the artifact cards in your graveyard alone")
            .battlefield(P0, &[ARMIX, SCIMITAR])
            .hand(P0, &[HOLE])
            .graveyard(P0, &[SCIMITAR, ELK])
            .permanents(P1, BIG_ELK)
            .battlefield(P1, &[SCIMITAR])
            .graveyard(P1, &[HOLE, HOLE, HOLE])
            .actions(&[
                ME.attacks_with(ARMIX),
                Resolve,
                ME.yes(),
                Resolve,
                ME.has(Zone::Graveyard, HOLE, 1),
                THEM.pt(ELK, 3, 2),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(ELK, 7, 6),
            ]),
        Scenario::new("Declining the discard shrinks nothing")
            .battlefield(P0, &[ARMIX])
            .hand(P0, &[HOLE])
            .permanents(P1, BIG_ELK)
            .actions(&[
                ME.attacks_with(ARMIX),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, HOLE, 1),
                THEM.pt(ELK, 7, 6),
            ]),
    ];
}
