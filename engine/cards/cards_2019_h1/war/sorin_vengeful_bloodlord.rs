// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin, Vengeful Bloodlord {2}{W}{B}
//! Legendary Planeswalker — Sorin, loyalty 4
//!
//! During your turn, creatures and planeswalkers you control have lifelink.
//! +2: Sorin deals 1 damage to target player or planeswalker.
//! −X: Return target creature card with mana value X from your graveyard to the battlefield. That
//! creature is a Vampire in addition to its other types.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SorinVengefulBloodlord
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                changed: &[Modification::AddSubtype(Subtype::Vampire)],
                ..onto_battlefield(target())
            })),
    ])
    .card();
