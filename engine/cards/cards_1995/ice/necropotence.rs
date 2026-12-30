// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropotence {B}{B}{B}
//! Enchantment
//!
//! Skip your draw step.
//! Whenever you discard a card, exile that card from your graveyard.
//! Pay 1 life: Exile the top card of your library face down. Put that card into your hand at the
//! beginning of your next end step.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necropotence
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        // A card that a replacement effect sent elsewhere is not in the graveyard to exile.
        Ability::triggered(&Trigger::discards(Players::You))
            .effect(&exile(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                top_of_library(&you(), 1),
            ))),
            delay_with(3, Objects::ExiledThisWay),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
