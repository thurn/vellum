// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulfire Grand Master {1}{W}
//! Creature — Human Monk, 2/2
//!
//! Lifelink
//! Instant and sorcery spells you control have lifelink.
//! {2}{U/R}{U/R}: The next time you cast an instant or sorcery spell from your hand this turn, put
//! that card into your hand instead of into your graveyard as it resolves.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulfireGrandMaster
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                instant_or_sorcery(),
                yours(),
                Filter::InZone(Zone::Stack),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::activated(Cost::mana(mana("{2}{U/R}{U/R}"))).effect(&Effect::Keyword(
            &KeywordEffect::NextResolveToHand {
                player: you(),
                spells: instant_or_sorcery(),
                from: Zone::Hand,
            },
        )),
    ])
    .card();
