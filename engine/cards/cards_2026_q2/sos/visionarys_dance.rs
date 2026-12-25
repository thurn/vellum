// Generated from the card store by `just card header`: notes go below the end marker.
//! Visionary's Dance {5}{U}{R}
//! Sorcery
//!
//! Create two 3/3 blue and red Elemental creature tokens with flying.
//! {2}, Discard this card: Look at the top two cards of your library. Put one of them into your
//! hand and the other into your graveyard.
// End of the generated card header.
// Provisional (unread 219fb345975d, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Visionary's Dance
static ELEMENTAL: CardDef = Token::ElementalTokenUr33.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::VisionarysDance
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ELEMENTAL, 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&dig_choose(
                you(),
                2,
                &Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                },
                LibraryRest::Graveyard,
            )),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
