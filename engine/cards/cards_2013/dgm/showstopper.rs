// Generated from the card store by `just card header`: notes go below the end marker.
//! Showstopper {1}{B}{R}
//! Instant
//!
//! Until end of turn, creatures you control gain "When this creature dies, it deals 2 damage to
//! target creature an opponent controls."
// End of the generated card header.
// Provisional (unread cb1890396961, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Showstopper
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a creature given Showstopper's ability deals damage as it dies to Lightning Bolt",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            "Mountain",
            "Mountain",
            "Mountain",
            "Swamp",
            "Silvercoat Lion",
        ],
    )
    .hand(P0, &["Showstopper", "Lightning Bolt"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Ornithopter"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Showstopper"),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, "Lightning Bolt"),
        Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 20,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Showstopper"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some("Silvercoat Lion"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some("Ornithopter"),
            count: 1,
        }),
    ])];
}
