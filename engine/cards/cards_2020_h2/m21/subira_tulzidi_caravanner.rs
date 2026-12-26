// Generated from the card store by `just card header`: notes go below the end marker.
//! Subira, Tulzidi Caravanner {2}{R}
//! Legendary Creature — Human Shaman, 2/3
//!
//! Haste
//! {1}: Another target creature with power 2 or less can't be blocked this turn.
//! {1}{R}, {T}, Discard your hand: Until end of turn, whenever a creature you control with power 2
//! or less deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SubiraTulzidiCaravanner
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
                )
                .other(),
            )
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::TAP, CostPart::DiscardHand],
        ))
        .effect(&grant_trigger(2)),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ])),
                Dealing::Combat,
                DealtTo::Player,
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
