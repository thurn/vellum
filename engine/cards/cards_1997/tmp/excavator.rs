// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavator {2}
//! Artifact
//!
//! {T}, Sacrifice a basic land: Target creature gains landwalk of each of the land types of the
//! sacrificed land until end of turn. (It can't be blocked as long as defending player controls a
//! land of any of those types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The sacrificed land", as it last was on the battlefield.
const LAND: Objects = Objects::Paid(CostAction::Sacrifice);

static LANDWALKS: [Effect; 18] = landwalk_of_each_land_type!(LAND, target());

pub static CARD: CardDef = Printed::Excavator
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ])),
    ]))
    .target(&TargetSpec::creature())
    .effect(&sequence(&LANDWALKS))])
    .grants(&NONBASIC_LANDWALKS)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Omo's everything counter makes the sacrificed Forest a Desert too.
        Scenario::new("a sacrificed Forest that is every land type gives desertwalk")
            .interaction(&[Card::OmoQueenOfVesuva, Card::RamunapRuins])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Excavator),
                    Permanent::new(Card::OmoQueenOfVesuva).tapped(),
                    Permanent::new(Card::GrizzlyBears),
                    Permanent::new(Card::Forest).counters(CounterKind::Everything, 1),
                ],
            )
            .battlefield(P1, &[Card::RamunapRuins, Card::SavannahLions])
            .actions(&[
                ME.activates(Card::Excavator, 0),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GrizzlyBears),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
