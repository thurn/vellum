// Generated from the card store by `just card header`: notes go below the end marker.
//! Howlpack Wolf {2}{R}
//! Creature — Wolf, 3/3
//!
//! This creature can't block unless you control another Wolf or Werewolf.
// End of the generated card header.
// Provisional (unread 73a49a24ed61, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlpackWolf
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Subtype(Subtype::Werewolf),
                ]),
                Filter::Whose(&Players::You),
            ]),
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
