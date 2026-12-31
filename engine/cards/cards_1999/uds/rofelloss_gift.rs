// Generated from the card store by `just card header`: notes go below the end marker.
//! Rofellos's Gift {G}
//! Sorcery
//!
//! Reveal any number of green cards in your hand. Return an enchantment card from your graveyard to
//! your hand for each card revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RofellossGift
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
            filter: Filter::Colors(Colors::GREEN),
        }),
        Effect::ChooseCards {
            player: you(),
            among: cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::ENCHANTMENT),
            ),
            count: Amount::ThatMany,
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose),
        },
        return_to_hand(those()),
    ]))])
    .card();
