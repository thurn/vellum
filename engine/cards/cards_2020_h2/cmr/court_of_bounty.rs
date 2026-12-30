// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Bounty {2}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, you may put a land card from your hand onto the battlefield. If
//! you're the monarch, instead you may put a creature or land card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may put a [land, or with the crown a creature or land] card from your hand onto the
/// battlefield."
const fn put_from_hand(filter: Filter) -> Effect {
    may_choose_hidden(
        you(),
        cards_in(Zone::Hand, &Players::You, filter),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    )
}

const LAND: Effect = sequence(&[
    put_from_hand(Filter::Types(Types::LAND)),
    put_onto_battlefield(&onto_battlefield(those())),
]);
const CREATURE_OR_LAND: Effect = sequence(&[
    put_from_hand(Filter::Types(Types::CREATURE.union(Types::LAND))),
    put_onto_battlefield(&onto_battlefield(those())),
]);

static UPKEEP: Effect = if_else(
    Condition::Holds(Players::You, PlayerDesignation::Monarch),
    &CREATURE_OR_LAND,
    &LAND,
);

pub static CARD: CardDef = Printed::CourtOfBounty
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&UPKEEP),
    ])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COURT: &str = Card::CourtOfBounty;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The monarch may put a creature from their hand onto the battlefield")
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[COURT, Prop::Vanilla])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(COURT),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("A player who lost the crown may put only a land onto the battlefield")
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[COURT, Prop::Flier, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(COURT),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.picks_up_to(Card::Mountain),
                ME.controls(Card::Mountain, 1),
                ME.has(Zone::Hand, Prop::Flier, 1),
            ]),
    ];
}
