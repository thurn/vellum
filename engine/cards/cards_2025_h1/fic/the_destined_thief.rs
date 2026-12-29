// Generated from the card store by `just card header`: notes go below the end marker.
//! The Destined Thief {2}{U}
//! Legendary Creature — Human Rogue, 2/2
//!
//! The Destined Thief can't be blocked.
//! {U}, {T}: Another target creature you control can't be blocked this turn.
//! Whenever one or more creatures you control deal combat damage to one or more players, draw a
//! card, then discard a card. If you have a full party, instead draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::TheDestinedThief
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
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
        Ability::triggered(&Trigger::combat_damage_to_players_together(
            Players::EachPlayer,
            &YOUR_CREATURES,
        ))
        .effect(&if_else(
            Condition::Compare(
                Amount::Party(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &draw(you(), 3),
            &sequence(&[draw(you(), 1), discard(you(), 1)]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
