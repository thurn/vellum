// Generated from the card store by `just card header`: notes go below the end marker.
//! Solitary Confinement {2}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you discard a card.
//! Skip your draw step.
//! You have shroud. (You can't be the target of spells or abilities.)
//! Prevent all damage that would be dealt to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolitaryConfinement
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::SHROUD),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::prevents_damage_to(Players::You)),
    ])
    .card();
