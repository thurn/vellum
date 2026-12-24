// Generated from the card store by `just card header`: notes go below the end marker.
//! Daughter of the Deep {1}{U}
//! Creature — Merfolk Noble, 2/1
//!
//! Whenever you draw your second card each turn, create a 1/1 blue Merfolk creature token.
//! {U}, {T}: Target Merfolk can't be blocked this turn.
// End of the generated card header.
// Provisional (unread b0e513128167, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Daughter of the Deep
static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef =
    Printed::DaughterOfTheDeep
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &MERFOLK, 1)),
            Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Subtype(Subtype::Merfolk),
                ))
                .effect(&change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                )),
        ])
        .card()
        .creating(&[&MERFOLK]);
