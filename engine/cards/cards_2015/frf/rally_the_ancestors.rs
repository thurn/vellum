// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Ancestors {X}{W}{W}
//! Instant
//!
//! Return each creature card with mana value X or less from your graveyard to the battlefield.
//! Exile those creatures at the beginning of your next upkeep. Exile Rally the Ancestors.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyTheAncestors
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            return_to_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
            )),
            delay_with(1, those()),
            exile(this()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent's upkeep passes, and both returned creatures are exiled at the
        // caster's next one.
        Scenario::new("The returned creatures are exiled at the caster's next upkeep")
            .hand(P0, &[Card::RallyTheAncestors])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .graveyard(P0, &[Prop::GreenCreature, Prop::Vanilla, Prop::Flier])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::RallyTheAncestors),
                ME.x(2),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                ME.has(Zone::Exile, Card::RallyTheAncestors, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Vanilla, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
