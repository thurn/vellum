// Generated from the card store by `just card header`: notes go below the end marker.
//! Urtet, Remnant of Memnarch {3}
//! Legendary Artifact Creature — Myr, 2/2
//!
//! Whenever you cast a Myr spell, create a 1/1 colorless Myr artifact creature token.
//! At the beginning of combat on your turn, untap each Myr you control.
//! {W}{U}{B}{R}{G}, {T}: Put three +1/+1 counters on each Myr you control. Activate only during
//! your turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Urtet, Remnant of Memnarch
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::UrtetRemnantOfMemnarch
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Subtype(Subtype::Myr)))
            .effect(&create_tokens(you(), &MYR, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &Effect::Untap(permanents(Filter::All(&[
                Filter::Subtype(Subtype::Myr),
                Filter::Whose(&Players::You),
            ]))),
        ),
        Ability::activated(Cost::of(mana("{W}{U}{B}{R}{G}"), &[CostPart::TAP]))
            .during_your_turn()
            .effect(&add_counters(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Myr),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                3,
            )),
    ])
    .card()
    .creating(&[&MYR]);
