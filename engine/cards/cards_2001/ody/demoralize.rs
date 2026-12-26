// Generated from the card store by `just card header`: notes go below the end marker.
//! Demoralize {2}{R}
//! Instant
//!
//! All creatures gain menace until end of turn. (They can't be blocked except by two or more
//! creatures.)
//! Threshold — If there are seven or more cards in your graveyard, creatures can't block this turn.
// End of the generated card header.
// Provisional (unread 845f417fe1b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Demoralize
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(Filter::Types(Types::CREATURE))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Threshold")])
    .card();
