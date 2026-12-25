// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Reliant, From Hell's Heart {2}{B}{B}
//! Legendary Artifact — Spacecraft, 4/3
//!
//! Whenever U.S.S. Reliant enters or deals combat damage to a player, return target creature card
//! with mana value 4 or less from your graveyard to the battlefield with a finality counter on it.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
//! 10+ | Flying
// End of the generated card header.
// Provisional (unread 0a506936da52, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
static JOINED_EFFECT_0: Effect = put_onto_battlefield(&PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
    changed: &[],
    attacking_if: None,
    counters_if: None,
});

pub static CARD: CardDef = Printed::USSReliantFromHellsHeart
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(4),
                ]),
            ))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(4),
                ]),
            ))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<10>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
