// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon Blackblade {1}{W}{W}
//! Legendary Planeswalker — Gideon, loyalty 4
//!
//! During your turn, Gideon Blackblade is a 4/4 Human Soldier creature with indestructible that's
//! still a planeswalker.
//! Prevent all damage that would be dealt to Gideon Blackblade during your turn.
//! +1: Up to one other target creature you control gains your choice of vigilance, lifelink, or
//! indestructible until end of turn.
//! −6: Exile target nonland permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Replaced;

const YOUR_TURN: Condition = Condition::TurnOf(Players::You);

static CHOICE: [Modification; 3] = [
    Modification::AddKeywords(Keywords::VIGILANCE),
    Modification::AddKeywords(Keywords::LIFELINK),
    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
];

pub static CARD: CardDef = Printed::GideonBlackblade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(YOUR_TURN),
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Human),
                Modification::AddSubtype(Subtype::Soldier),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::This)),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        })
        .only_if(&YOUR_TURN),
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify_by_choice(target(), &CHOICE, Duration::EndOfTurn)),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&exile(target())),
    ])
    .card();
