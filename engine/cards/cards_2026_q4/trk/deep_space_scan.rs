// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Space Scan {4}{U}{U}
//! Sorcery
//!
//! Strange new worlds — Draw X cards, where X is the number of differently named lands you control.
//! You have no maximum hand size until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_NAMES: Amount = Amount::Distinct(
    Quality::Name,
    &permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
);

pub static CARD: CardDef = Printed::DeepSpaceScan
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: LAND_NAMES,
        },
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                when: When::AsUsual,
            },
            Duration::UntilYourNextTurn,
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();
