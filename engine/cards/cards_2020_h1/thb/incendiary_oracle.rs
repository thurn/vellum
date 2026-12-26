// Generated from the card store by `just card header`: notes go below the end marker.
//! Incendiary Oracle {1}{R}
//! Creature — Human Shaman, 2/2
//!
//! {1}{R}: This creature gets +1/+0 until end of turn.
//! If a creature dealt damage by this creature this turn would die, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature this creature dealt damage to this turn.
const BURNED: Filter = Filter::All(&[creature(), Filter::DealtDamageByThisThisTurn]);

pub static CARD: CardDef = Printed::IncendiaryOracle
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::replacing(&Replacement::dies_to(&BURNED, Zone::Exile)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORACLE: &str = Card::IncendiaryOracle;

    /// The Oracle attacks a player who controls `BLOCKERS`, one of which blocks it.
    const fn attacking(name: &'static str, blockers: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[ORACLE])
            .battlefield(P1, blockers)
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Its ruling: a creature that dies at the same time as the Oracle is exiled instead.
        attacking(
            "A creature that dies with the Oracle it fought is exiled",
            &[Prop::GreenCreature],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ORACLE),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, ORACLE, 1),
            THEM.has(Zone::Exile, Prop::GreenCreature, 1),
            THEM.has(Zone::Graveyard, Prop::GreenCreature, 0),
        ]),
        // Its other ruling: once the Oracle has left, a creature it damaged dies as usual.
        attacking(
            "A creature the Oracle damaged dies as usual once the Oracle has left",
            &[Prop::GreenWhiteCreature],
        )
        .interaction(&[Card::Murder])
        .battlefield(P0, &[ORACLE, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[Card::Murder])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ORACLE),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, ORACLE, 1),
            ME.casts(Card::Murder),
            Resolve,
            THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            THEM.has(Zone::Exile, Prop::GreenWhiteCreature, 0),
        ]),
        // Whatever kills it later in the turn, only the creature that was dealt damage is exiled.
        attacking(
            "A creature the Oracle damaged is exiled when a spell kills it later that turn",
            &[Prop::ColorlessCreature, Prop::GreenCreature],
        )
        .interaction(&[Card::HolyStrength, Card::WrathOfGod])
        .battlefield(
            P0,
            &[
                ORACLE,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P0, &[Card::HolyStrength, Card::WrathOfGod])
        .actions(&[
            ME.casts(Card::HolyStrength),
            ME.targets(Prop::ColorlessCreature),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ORACLE),
            THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(ORACLE, 1),
            THEM.controls(Prop::ColorlessCreature, 1),
            ME.casts(Card::WrathOfGod),
            Resolve,
            THEM.has(Zone::Exile, Prop::ColorlessCreature, 1),
            THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
        ]),
    ];
}
