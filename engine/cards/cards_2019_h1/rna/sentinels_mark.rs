// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel's Mark {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+2 and has vigilance.
//! Addendum — When this Aura enters, if you cast it during your main phase, enchanted creature
//! gains lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelsMark
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        ))
        .only_if(&Condition::AsCast(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Phase(TurnPhase::Main),
        })),
    ])
    .flavor_words(&[FlavorWord::new(2, "Addendum")])
    .card();
