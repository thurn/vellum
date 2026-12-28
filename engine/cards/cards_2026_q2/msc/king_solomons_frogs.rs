// Generated from the card store by `just card header`: notes go below the end marker.
//! King Solomon's Frogs {3}{W}
//! Legendary Artifact
//!
//! Flash
//! When King Solomon's Frogs enters, if you cast it, for each opponent, exile up to one target
//! permanent that player controls with mana value 3 or greater. For each permanent exiled this way,
//! its controller draws a card.
//! {3}, {T}, Exile King Solomon's Frogs: You become the monarch.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KingSolomonsFrogs
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[
            exile(target()),
            for_each_object(those(), &draw(controller_of(Objects::Each), 1)),
        ]))
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, mana_value_at_least(3))
                .for_each_opponent(),
        )
        .only_if(&Condition::Cast(Objects::This)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .effect(&become_monarch(you())),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FROGS: &str = Card::KingSolomonsFrogs;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("each opponent loses a permanent to the Frogs and draws for it")
                .seats(3)
                .interaction(&[GIANT])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
                )
                .battlefield(P1, &[GIANT])
                .battlefield(P2, &[GIANT])
                .hand(P0, &[FROGS])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .library(P2, &[Card::Island; 3])
                .actions(&[
                    ME.casts(FROGS),
                    Resolve,
                    ME.target_count(2),
                    ME.targets(GIANT),
                    Resolve,
                    THEM.has(Zone::Exile, GIANT, 1),
                    Player(P2).has(Zone::Exile, GIANT, 1),
                    THEM.has(Zone::Hand, Card::Island, 1),
                    Player(P2).has(Zone::Hand, Card::Island, 1),
                    ME.has(Zone::Hand, Card::Island, 0),
                ]),
        ];
}
