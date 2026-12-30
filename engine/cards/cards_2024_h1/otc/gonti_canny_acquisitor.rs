// Generated from the card store by `just card header`: notes go below the end marker.
//! Gonti, Canny Acquisitor {2}{B}{G}{U}
//! Legendary Creature — Aetherborn Rogue, 5/5
//!
//! Spells you cast but don't own cost {1} less to cast.
//! Whenever one or more creatures you control deal combat damage to a player, look at the top card
//! of that player's library, then exile it face down. You may play that card for as long as it
//! remains exiled, and mana of any type can be spent to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COMBAT_DAMAGE_TO_PLAYER: Trigger =
    Trigger::combat_damage_batch(creature_you_control(), Players::EachPlayer);

pub static CARD: CardDef = Printed::GontiCannyAcquisitor
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Not(&Filter::OwnedByController),
            SpellCost::Less(1),
        )),
        Ability::triggered(&COMBAT_DAMAGE_TO_PLAYER).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::ThatPlayer, 1)),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: those(),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ])),
    ])
    .card();
