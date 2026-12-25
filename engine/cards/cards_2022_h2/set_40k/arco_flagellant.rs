// Generated from the card store by `just card header`: notes go below the end marker.
//! Arco-Flagellant {2}{B}
//! Creature — Human, 3/1
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! This creature can't block.
//! Endurant — Pay 3 life: This creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 304309c89dfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcoFlagellant
    .abilities(&[
        Ability::SQUAD,
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(3)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Endurant")])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();
