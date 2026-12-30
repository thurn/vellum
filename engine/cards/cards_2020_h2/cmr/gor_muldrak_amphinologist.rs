// Generated from the card store by `just card header`: notes go below the end marker.
//! Gor Muldrak, Amphinologist {1}{G}{U}
//! Legendary Creature — Human Scout, 3/2
//!
//! You and permanents you control have protection from Salamanders.
//! At the beginning of your end step, each player who controls the fewest creatures creates a 4/3
//! blue Salamander Warrior creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Amphin Mutineer
static SALAMANDER_WARRIOR: CardDef = Token::SalamanderWarriorToken.card();

const SALAMANDERS: Protection = Protection::From(&Filter::Subtype(Subtype::Salamander));

/// The creatures that "you" control, read for each player in turn.
const YOUR_CREATURES: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::You,
    filter: creature(),
});
const CONTROLS_THE_FEWEST_CREATURES: Condition = Condition::Compare(
    YOUR_CREATURES,
    Comparison::AtMost,
    Amount::Fewest(Players::EachPlayer, &YOUR_CREATURES),
);

pub static CARD: CardDef = Printed::GorMuldrakAmphinologist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayerProtection(SALAMANDERS),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(yours()),
            condition: None,
            modifications: &[Modification::AddProtection(SALAMANDERS)],
        })
        .in_paragraph_before(),
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::You) }).effect(
            &create_tokens(
                Players::Who(&Players::EachPlayer, &CONTROLS_THE_FEWEST_CREATURES),
                &SALAMANDER_WARRIOR,
                1,
            ),
        ),
    ])
    .card()
    .creating(&[&SALAMANDER_WARRIOR]);
