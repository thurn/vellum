// Generated from the card store by `just card header`: notes go below the end marker.
//! Mouth {2}{G}
//! Sorcery
//!
//! Create a 3/3 green Hippo creature token.
//!
//! Feed {3}{G}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Draw a card for each creature you control with power 3 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HIPPO: CardDef = Token::HippoToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::MouthFeed,
    PrintedShape::Mouth,
    &[
        Printed::Mouth.abilities(&[Ability::spell().effect(&create_tokens(you(), &HIPPO, 1))]),
        Printed::Feed
            .abilities(&[Ability::spell().effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    power_at_least(3),
                ]))),
            })])
            .casting(&[CastingOption::Aftermath]),
    ],
)
.creating(&[&HIPPO]);
