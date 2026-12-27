// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog's Reclaimer {4}{U}
//! Creature — Eldrazi Processor, 2/5
//!
//! Devoid (This card has no color.)
//! When this creature enters, you may put a card an opponent owns from exile into that player's
//! graveyard. If you do, return target instant or sorcery card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlamogsReclaimer
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::process(1)])),
            if_then(if_you_do(), &return_to_hand(target())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
