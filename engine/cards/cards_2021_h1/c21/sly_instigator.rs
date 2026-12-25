// Generated from the card store by `just card header`: notes go below the end marker.
//! Sly Instigator {3}{U}
//! Creature — Human Wizard, 2/4
//!
//! {U}, {T}: Until your next turn, target creature an opponent controls can't be blocked. Goad that
//! creature. (Until your next turn, that creature attacks each combat if able and attacks a player
//! other than you if able.)
// End of the generated card header.
// Provisional (unread fc9e272b45dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlyInstigator
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::UntilYourNextTurn,
                ),
                goad(target()),
            ]))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
