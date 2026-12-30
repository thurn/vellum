// Generated from the card store by `just card header`: notes go below the end marker.
//! Termination Facilitator {1}{B}
//! Creature — Human Assassin, 1/3
//!
//! {T}: Put a bounty counter on target creature or planeswalker. Activate only as a sorcery.
//! Whenever a creature or planeswalker an opponent controls with a bounty counter on it is dealt
//! damage, destroy it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TerminationFacilitator
    .abilities(&[
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Bounty, 1)),
        Ability::triggered(&Trigger::is_dealt_damage(
            Subject::A(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                Filter::Whose(&Players::EachOpponent),
                with_counter(CounterKind::Bounty),
            ])),
            false,
        ))
        .effect(&destroy(that_card())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FACILITATOR: &str = Card::TerminationFacilitator;
    const JACE: &str = Prop::Planeswalker;
    const WARD: &str = Prop::Regeneration;
    /// A 4/4, which survives Shock.
    const ANGEL: &str = Card::SerraAngel;

    const BOUNTY_ANGEL: &[Permanent] = &[Permanent::new(ANGEL).counters(CounterKind::Bounty, 1)];

    /// Player 0 shocks `victim`.
    const fn shocked(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::Shock])
            .battlefield(P0, &[FACILITATOR, Card::Mountain])
            .hand(P0, &[Card::Shock])
    }

    pub const SCENARIOS: &[Scenario] = &[
        shocked("A planeswalker with a bounty is destroyed by any damage")
            .battlefield(P1, &[JACE])
            .actions(&[
                ME.activates(FACILITATOR, 0),
                ME.targets(JACE),
                Resolve,
                ME.casts(Card::Shock),
                ME.targets(JACE),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, JACE, 1),
            ]),
        shocked("An opponent's creature with a bounty is destroyed by damage it would survive")
            .interaction(&[Card::Shock, ANGEL])
            .permanents(P1, BOUNTY_ANGEL)
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(ANGEL),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, ANGEL, 1),
            ]),
        shocked("Regeneration saves the creature from the destroy")
            .interaction(&[Card::Shock, ANGEL])
            .permanents(P1, BOUNTY_ANGEL)
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[WARD])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(ANGEL),
                Resolve,
                ME.passes(),
                THEM.casts(WARD),
                THEM.targets(ANGEL),
                Resolve,
                stack(0),
                THEM.controls(ANGEL, 1),
            ]),
        shocked("A creature of yours with a bounty is not destroyed")
            .interaction(&[Card::Shock, ANGEL])
            .permanents(P0, BOUNTY_ANGEL)
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(ANGEL),
                Resolve,
                stack(0),
                ME.controls(ANGEL, 1),
            ]),
        shocked("A creature without a bounty is not destroyed")
            .interaction(&[Card::Shock, ANGEL])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(ANGEL),
                Resolve,
                stack(0),
                THEM.controls(ANGEL, 1),
            ]),
    ];
}
