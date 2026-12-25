// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirler Rogue {2}{U}{U}
//! Creature — Human Rogue Artificer, 2/2
//!
//! When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with
//! flying.
//! Tap two untapped artifacts you control: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread fe3b99aab25d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Whirler Rogue
use vellum_card::cost::{Chosen, Measure};
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WhirlerRogue
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .target(&TargetSpec::creature())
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
    .creating(&[&THOPTER]);
