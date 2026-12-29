// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Esper Valigarmanda {3}{R}
//! Enchantment Creature — Saga Drake, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Exile an instant or sorcery card from each graveyard.
//! II, III, IV — Add {R} for each lore counter on this Saga. You may cast an instant or sorcery
//! card exiled with this Saga, and mana of any type can be spent to cast that spell.
//! Flying, haste
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonEsperValigarmanda
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::chapter(1).effect(&for_each_player(
            each_player(),
            &sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Graveyard, &that_player(), instant_or_sorcery()),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile_linked(those()),
            ]),
        )),
        Ability::chapters::<2, 4>().effect(&sequence(&[
            add_mana_of_kind(
                you(),
                ManaColor::Red,
                Amount::Counters(Objects::This, CounterKind::Lore),
            ),
            may_cast_on(
                you(),
                matching(&exiled_with_this(), instant_or_sorcery()),
                &const { CastTerms::PLAIN.any_mana() },
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
