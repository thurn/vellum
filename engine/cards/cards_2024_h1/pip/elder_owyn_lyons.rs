// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Owyn Lyons {2}{W}{U}
//! Legendary Creature — Human Knight, 3/3
//!
//! Artifacts you control have ward {1}. (Whenever an artifact you control becomes the target of a
//! spell or ability an opponent controls, counter it unless that player pays {1}.)
//! When Elder Owyn Lyons enters or dies, return target artifact card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread dc2940823665, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = return_to_hand(target());

pub static CARD: CardDef = Printed::ElderOwynLyons
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
