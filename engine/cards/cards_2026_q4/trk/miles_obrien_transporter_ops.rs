// Generated from the card store by `just card header`: notes go below the end marker.
//! Miles O'Brien, Transporter Ops {2}{W}
//! Legendary Creature — Human Artificer, 3/3
//!
//! When Miles O'Brien enters, return up to one other target creature or artifact you control to its
//! owner's hand.
//! At the beginning of each end step, if a permanent was returned to your hand from the battlefield
//! this turn, draw a card.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MilesObrienTransporterOps
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_hand(&Filter::Any)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Miles O'Brien draws after a permanent returns from the battlefield")
            .interaction(&[Card::Unsummon])
            .battlefield(
                P0,
                &[Card::MilesObrienTransporterOps, Prop::Vanilla, Card::Island],
            )
            .hand(P0, &[Card::Unsummon])
            .library(P0, &[Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(Card::Unsummon),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        Scenario::new("Miles O'Brien ignores a card returned from a graveyard")
            .interaction(&[Card::RaiseDead])
            .battlefield(P0, &[Card::MilesObrienTransporterOps, Card::Swamp])
            .hand(P0, &[Card::RaiseDead])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                ME.casts(Card::RaiseDead),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.has(Zone::Hand, Card::Island, 0),
            ]),
    ];
}
