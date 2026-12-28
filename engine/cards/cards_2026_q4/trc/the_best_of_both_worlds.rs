// Generated from the card store by `just card header`: notes go below the end marker.
//! The Best of Both Worlds {4}{W}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Assimilate target nonartifact creature an opponent controls. (Gain control of it and put a
//! +1/+1 counter on it. It's a Borg artifact creature and loses all other creature types.)
//! II — Artifact creatures you control get +2/+2 until end of turn.
//! III — Exile the Borg assimilated with this Saga, then return it to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONARTIFACT_CREATURE_OF_AN_OPPONENT: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::ARTIFACT)),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::TheBestOfBothWorlds
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::permanent(NONARTIFACT_CREATURE_OF_AN_OPPONENT))
            .effect(&assimilate(target())),
        Ability::chapter(2).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                yours(),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::chapter(3).effect(&sequence(&[
            exile(assimilated_with_this()),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::TheBestOfBothWorlds;
    const BEARS: &str = Card::GrizzlyBears;
    const WOLF: &str = Prop::Vanilla;
    const RESONATOR: &str = Card::StrionicResonator;
    const SHIFT: &str = Card::Cloudshift;
    const SLIP: &str = Card::SlipOutTheBack;

    /// The Saga in its controller's draw step, about to gain its first lore counter, with cards for
    /// both players to draw until its last chapter.
    const fn from_chapter_one(
        name: &'static str,
        mine: &'static [&'static str],
        theirs: &'static [&'static str],
    ) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, mine)
            .battlefield(P1, theirs)
            .library(P0, &[Card::Swamp; 5])
            .library(P1, &[Card::Swamp; 5])
            .at(3, P0, TurnStep::Draw)
    }

    pub const SCENARIOS: &[Scenario] = &[
        from_chapter_one(
            "the last chapter gives the assimilated creature back as it was",
            &[SAGA],
            &[BEARS],
        )
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.has_subtype(BEARS, Subtype::Borg, true),
            ME.has_subtype(BEARS, Subtype::Bear, false),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.pt(BEARS, 5, 5),
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(7, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(BEARS, 0),
            THEM.controls(BEARS, 1),
            THEM.pt(BEARS, 2, 2),
            THEM.has_subtype(BEARS, Subtype::Borg, false),
            ME.has(Zone::Graveyard, SAGA, 1),
        ]),
        // The ruling: "its third chapter ability will exile all of the assimilated Borg and then
        // return them all to the battlefield under their owners' control."
        from_chapter_one(
            "the last chapter returns each creature that a copied first chapter assimilated",
            &[SAGA, RESONATOR, Card::Swamp, Card::Swamp],
            &[BEARS, WOLF],
        )
        .interaction(&[RESONATOR])
        .actions(&[
            ME.targets(BEARS),
            ME.activates(RESONATOR, 0),
            Resolve,
            ME.targets(WOLF),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(WOLF, 1),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(7, TurnStep::PrecombatMain),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.controls(WOLF, 1),
        ]),
        // A creature that left the battlefield and returned is a new object (CR 400.7).
        from_chapter_one(
            "the last chapter leaves an assimilated creature that was blinked",
            &[SAGA, Card::Plains],
            &[BEARS],
        )
        .interaction(&[SHIFT])
        .hand(P0, &[SHIFT])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(SHIFT),
            Resolve,
            ME.controls(BEARS, 1),
            ME.pt(BEARS, 2, 2),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(7, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
        // A phased-out creature is treated as though it doesn't exist (CR 702.26b).
        from_chapter_one(
            "the last chapter leaves an assimilated creature that is phased out",
            &[SAGA, Card::Island],
            &[BEARS],
        )
        .interaction(&[SLIP])
        .hand(P0, &[SLIP])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(7, TurnStep::PrecombatMain),
            ME.casts(SLIP),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            advance_to(9, TurnStep::PrecombatMain),
            ME.controls(BEARS, 1),
            ME.pt(BEARS, 4, 4),
        ]),
    ];
}
