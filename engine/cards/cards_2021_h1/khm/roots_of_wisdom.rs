// Generated from the card store by `just card header`: notes go below the end marker.
//! Roots of Wisdom {1}{G}
//! Sorcery
//!
//! Mill three cards, then return a land card or Elf card from your graveyard to your hand. If you
//! can't, draw a card. (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootsOfWisdom
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 3),
        sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::LAND),
                        Filter::Subtype(Subtype::Elf),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
    ]))])
    .card();
