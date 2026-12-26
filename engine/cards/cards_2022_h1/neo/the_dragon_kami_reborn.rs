// Generated from the card store by `just card header`: notes go below the end marker.
//! The Dragon-Kami Reborn {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — You gain 2 life. Look at the top three cards of your library. Exile one of them face
//! down with a hatching counter on it, then put the rest on the bottom of your library in any
//! order.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Dragon-Kami's Egg
//! Enchantment Creature — Egg, 0/1
//!
//! Whenever this creature or a Dragon you control dies, you may cast a creature spell from among
//! cards you own in exile with hatching counters on them without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "Cards you own in exile with hatching counters on them": every one, whichever ability put the
/// counter there.
const HATCHING: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        Filter::Owned(&Players::You),
        with_counter(CounterKind::Hatching),
    ]),
};

const FREE_CREATURE: CastTerms = CastTerms::FREE.spells(&creature());

pub static CARD: CardDef = card_with_shape(
    Card::TheDragonKamiReborn,
    PrintedShape::TheDragonKamiReborn,
    &[
        Printed::TheDragonKamiReborn.abilities(&[
            Ability::chapters::<1, 2>().effect(&sequence(&[
                gain_life(you(), 2),
                Effect::Dig {
                    player: you(),
                    library: Some(&Players::You),
                    look: Amount::Fixed(3),
                    take: Taken::FaceDown(1),
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Bottom(LibraryOrder::Any),
                },
                add_counters(those(), CounterKind::Hatching, 1),
            ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::DragonKamisEgg.abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
        ))
        .effect(&may_cast_on(you(), HATCHING, &FREE_CREATURE))]),
    ],
);
