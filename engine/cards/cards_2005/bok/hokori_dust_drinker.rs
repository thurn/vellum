// Generated from the card store by `just card header`: notes go below the end marker.
//! Hokori, Dust Drinker {2}{W}{W}
//! Legendary Creature — Spirit, 2/2
//!
//! Lands don't untap during their controllers' untap steps.
//! At the beginning of each player's upkeep, that player untaps a land they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HokoriDustDrinker
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::Types(Types::LAND))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                choose(
                    that_player(),
                    permanents_controlled_by(
                        &Players::ThatPlayer,
                        // Only a tapped permanent can be untapped (see CR 701.26b).
                        Filter::All(&[Filter::Types(Types::LAND), Filter::Tapped]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::Untap(those()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A player untaps one of their tapped lands in their upkeep and the other stays tapped",
    )
    .battlefield(P1, &[Card::HokoriDustDrinker])
    .permanents(
        P1,
        &[
            Permanent::new(Card::Island).tapped(),
            Permanent::new(Card::Swamp).tapped(),
        ],
    )
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        Resolve,
        THEM.chooses(DecisionKind::ChooseObject, Card::Island),
        THEM.tapped(Card::Island, 0),
        THEM.tapped(Card::Swamp, 1),
    ])];
}
