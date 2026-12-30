// Generated from the card store by `just card header`: notes go below the end marker.
//! Toymaker {2}
//! Artifact Creature — Spellshaper, 1/1
//!
//! {1}, {T}, Discard a card: Target noncreature artifact becomes an artifact creature with power
//! and toughness each equal to its mana value until end of turn. (It retains its abilities.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Toymaker
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ]),
    ))
    .effect(&modify(
        target(),
        &[
            Modification::SetBasePt(&Amount::ManaValue(target()), &Amount::ManaValue(target())),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
        ],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The artifact becomes a creature as large as its mana value until end of turn")
            .battlefield(P0, &[Card::Island, Card::Toymaker, Prop::Artifact])
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.activates(Card::Toymaker, 0),
                Resolve,
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.creature(Prop::Artifact, true),
                ME.pt(Prop::Artifact, 1, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.creature(Prop::Artifact, false),
            ]),
        Scenario::new("An opponent's artifact with mana value 0 dies as a 0/0")
            .battlefield(P0, &[Card::Island, Card::Toymaker])
            .battlefield(P1, &[Card::LotusPetal])
            .hand(P0, &[Card::Plains])
            .interaction(&[Card::LotusPetal])
            .actions(&[
                ME.activates(Card::Toymaker, 0),
                Resolve,
                THEM.has(Zone::Graveyard, Card::LotusPetal, 1),
            ]),
    ];
}
