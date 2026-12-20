// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of Velis Vel {1}{U}
//! Kindred Instant — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Until end of turn, target creature has base power and toughness 4/4, gains all creature types,
//! and gains flying.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfVelisVel
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddEveryCreatureType,
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dragonlord's Servant reduces the cost of the changeling instant")
            .interaction(&[Card::DragonlordsServant])
            .battlefield(P0, &[Card::DragonlordsServant, Card::Island])
            .hand(P0, &[Card::WingsOfVelisVel])
            .actions(&[
                ME.casts(Card::WingsOfVelisVel),
                Resolve,
                ME.tapped(Card::Island, 1),
                ME.pt(Card::DragonlordsServant, 4, 4),
            ]),
        Scenario::new("Wings gives every creature type and the counter still adds to the new base")
            .battlefield(P0, &[Card::Island; 2])
            .hand(P0, &[Card::WingsOfVelisVel])
            .permanents(
                P1,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(Card::WingsOfVelisVel),
                Resolve,
                THEM.pt(Prop::Vanilla, 5, 5),
                THEM.has_subtype(Prop::Vanilla, Subtype::Shapeshifter, true),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(Prop::Vanilla, 3, 2),
                THEM.has_subtype(Prop::Vanilla, Subtype::Shapeshifter, false),
            ]),
    ];
}
