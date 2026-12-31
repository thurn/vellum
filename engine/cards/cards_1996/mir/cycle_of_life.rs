// Generated from the card store by `just card header`: notes go below the end marker.
//! Cycle of Life {1}{G}{G}
//! Enchantment
//!
//! Return this enchantment to its owner's hand: Target creature you cast this turn has base power
//! and toughness 0/1 until your next upkeep. At the beginning of your next upkeep, put a +1/+1
//! counter on that creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CycleOfLife
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::RETURN_THIS]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::CastThisTurnByYou,
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::SetBasePt(
                        &Amount::Fixed(0),
                        &Amount::Fixed(1),
                    )],
                    Duration::UntilYourNextUpkeep,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&add_counters(carried_object(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cycle of Life: a creature you cast grows at your next upkeep")
            .battlefield(
                P0,
                &[Card::CycleOfLife, Card::Forest, Card::Forest, Card::Forest],
            )
            .hand(P0, &[Prop::GreenCreature])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.activates(Card::CycleOfLife, 0),
                ME.has(Zone::Hand, Card::CycleOfLife, 1),
                Resolve,
                ME.pt(Prop::GreenCreature, 0, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                ME.pt(Prop::GreenCreature, 0, 1),
                advance_to(3, TurnStep::Draw),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
                ME.pt(Prop::GreenCreature, 3, 3),
            ]),
        Scenario::new("Cycle of Life: only a creature you cast this turn is a target")
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::CycleOfLife])
            .actions(&[
                ME.casts(Card::CycleOfLife),
                Resolve,
                ME.can_activate(Card::CycleOfLife, false),
            ]),
    ];
}
