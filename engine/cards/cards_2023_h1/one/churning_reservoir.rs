// Generated from the card store by `just card header`: notes go below the end marker.
//! Churning Reservoir {R}
//! Artifact
//!
//! At the beginning of your upkeep, put an oil counter on another target nontoken artifact or
//! creature you control.
//! {2}, {T}: Create a 1/1 red Phyrexian Goblin creature token. Activate only if an oil counter was
//! removed from a permanent you controlled this turn or a permanent with an oil counter on it was
//! put into a graveyard this turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PHYREXIAN_GOBLIN: CardDef = Token::PhyrexianGoblinToken.card();

const NONTOKEN_ARTIFACT_OR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
    Filter::Not(&Filter::Token),
    yours(),
]);

/// "An oil counter was removed from a permanent you controlled this turn."
const OIL_REMOVED: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::CountersRemoved(CounterKind::Oil),
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// "A permanent with an oil counter on it was put into a graveyard this turn."
const OILED_PUT_INTO_GRAVEYARD: Condition = Condition::Compare(
    Amount::Tally(
        Players::EachPlayer,
        Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
            &with_counter(CounterKind::Oil),
            Some(Zone::Battlefield),
        )),
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::ChurningReservoir
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::permanent(NONTOKEN_ARTIFACT_OR_CREATURE).other())
            .effect(&add_counters(target(), CounterKind::Oil, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::Any(&[OIL_REMOVED, OILED_PUT_INTO_GRAVEYARD]))
            .effect(&create_tokens(you(), &PHYREXIAN_GOBLIN, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
