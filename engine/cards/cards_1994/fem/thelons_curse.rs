// Generated from the card store by `just card header`: notes go below the end marker.
//! Thelon's Curse {G}{G}
//! Enchantment
//!
//! Blue creatures don't untap during their controllers' untap steps.
//! At the beginning of each player's upkeep, that player may choose any number of tapped blue
//! creatures they control and pay {U} for each creature chosen this way. If the player does, untap
//! those creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EACH: ManaCost = mana("{U}");

const TAPPED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Tapped,
    Filter::Colors(Colors::BLUE),
]);

pub static CARD: CardDef = Printed::ThelonsCurse
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::BLUE),
            ]))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                choose_payable(
                    that_player(),
                    permanents_controlled_by(&Players::ThatPlayer, TAPPED),
                    &EACH,
                    Prompt::new(Purpose::Choose),
                ),
                may_pay_cost(
                    that_player(),
                    Cost::part(&CostPart::ManaForEach(ManaColor::Blue, &Amount::ThatMany)),
                ),
                if_then(Condition::Did, &Effect::Untap(those())),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
