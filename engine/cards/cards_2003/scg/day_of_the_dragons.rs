// Generated from the card store by `just card header`: notes go below the end marker.
//! Day of the Dragons {4}{U}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, exile all creatures you control. Then create that many 5/5 red
//! Dragon creature tokens with flying.
//! When this enchantment leaves the battlefield, sacrifice all Dragons you control. Then return the
//! exiled cards to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Day of the Dragons
use vellum_card::PutOnto;
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DayOfTheDragons
    .abilities(&[
        when_enters(&sequence(&[
            exile_linked(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            create_tokens_arriving(you(), &DRAGON, Amount::ThatMany, Arrival::NONE),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
            sacrifice(permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::Whose(&Players::You),
            ]))),
            put_onto_battlefield(&PutOnto {
                objects: exiled_with_this(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::StopThen]),
        Wording::of(1).joined(&[Join::StopThen]),
    ])
    .card()
    .creating(&[&DRAGON]);
