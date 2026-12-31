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

    const OMO: &str = names::OMO_QUEEN_OF_VESUVA;
    const DESERT: &str = names::RAMUNAP_RUINS;
    const BEARS: &str = names::GRIZZLY_BEARS;
    const LIONS: &str = names::SAVANNAH_LIONS;
    const FOREST: &str = names::FOREST;

    pub const SCENARIOS: &[Scenario] = &[
        // Omo's everything counter makes the sacrificed Forest a Desert too.
        Scenario::new("a sacrificed Forest that is every land type gives desertwalk")
            .interaction(&[OMO, DESERT])
            .permanents(
                P0,
                &[
                    Permanent::new(names::EXCAVATOR),
                    Permanent::new(OMO),
                    Permanent::new(BEARS),
                    Permanent::new(FOREST).counters(CounterKind::Everything, 1),
                ],
            )
            .battlefield(P1, &[DESERT, LIONS])
            .actions(&[
                ME.activates(names::EXCAVATOR, 0),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
