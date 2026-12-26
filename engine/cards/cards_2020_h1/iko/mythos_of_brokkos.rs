// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythos of Brokkos {2}{G}{G}
//! Sorcery
//!
//! If {U}{B} was spent to cast this spell, search your library for a card, put that card into your
//! graveyard, then shuffle.
//! Return up to two permanent cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythosOfBrokkos
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::SpentMana(mana("{U}{B}")),
            &search(you(), Filter::Any, Found::IntoGraveyard),
        ),
        Effect::ChooseCards {
            player: you(),
            among: cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            ),
            count: Amount::Fixed(2),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose),
        },
        return_to_hand(those()),
    ]))])
    .card();
