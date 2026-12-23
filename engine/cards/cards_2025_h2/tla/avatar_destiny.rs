// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar Destiny {2}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature gets +1/+1 for each creature card in your graveyard and is an Avatar in
//! addition to its other types.
//! When enchanted creature dies, mill cards equal to its power. Return this card to its owner's
//! hand and up to one creature card milled this way to the battlefield under your control.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS: Amount = Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature()));

pub static CARD: CardDef = Printed::AvatarDestiny
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[creature(), yours()]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::plus_pt_by(&CREATURE_CARDS, &CREATURE_CARDS),
                Modification::AddSubtype(Subtype::Avatar),
            ],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::AttachedTo,
        ))
        .effect(&sequence(&[
            Effect::Mill {
                player: you(),
                count: Amount::Power(Objects::TriggeredOn),
            },
            may_choose(
                you(),
                Objects::Matching(&those(), creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
            return_to_hand(this_card_in_graveyard()),
        ])),
    ])
    .card();
