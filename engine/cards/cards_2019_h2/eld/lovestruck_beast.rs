// Generated from the card store by `just card header`: notes go below the end marker.
//! Lovestruck Beast {2}{G}
//! Creature — Beast Noble, 5/5
//!
//! This creature can't attack unless you control a 1/1 creature.
//!
//! Heart's Desire {G}
//! Sorcery — Adventure
//!
//! Create a 1/1 white Human creature token. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lovestruck Beast // Heart's Desire
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::LovestruckBeast,
    PrintedShape::LovestruckBeast,
    &[
        Printed::LovestruckBeast.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(1)),
                    Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::Number(1)),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )))]),
        Printed::HeartsDesire.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &HUMAN,
            1,
        ))]),
    ],
)
.creating(&[&HUMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
