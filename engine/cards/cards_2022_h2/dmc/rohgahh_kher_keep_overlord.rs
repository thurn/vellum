// Generated from the card store by `just card header`: notes go below the end marker.
//! Rohgahh, Kher Keep Overlord {3}{B}{R}
//! Legendary Creature — Kobold Warrior, 4/4
//!
//! Other Kobolds you control get +2/+2.
//! Whenever you cast a Kobold spell, you may pay {2}. If you do, create a 4/4 red Dragon creature
//! token with flying.
//! Whenever you cast a Dragon spell, create a 0/1 red Kobold creature token named Kobolds of Kher
//! Keep.
// End of the generated card header.
// Provisional (unread b394d6ca8658, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rohgahh, Kher Keep Overlord
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();
static KOBOLDS_OF_KHER_KEEP: CardDef = Token::KoboldsOfKherKeep.card();

pub static CARD: CardDef = Printed::RohgahhKherKeepOverlord
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Kobold),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Kobold),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &create_tokens(you(), &DRAGON, 1)),
        ])),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Dragon),
        ))
        .effect(&create_tokens(you(), &KOBOLDS_OF_KHER_KEEP, 1)),
    ])
    .card()
    .creating(&[&DRAGON, &KOBOLDS_OF_KHER_KEEP]);
