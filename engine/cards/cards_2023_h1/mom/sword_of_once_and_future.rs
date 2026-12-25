// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Once and Future {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from blue and from black.
//! Whenever equipped creature deals combat damage to a player, surveil 2. Then you may cast an
//! instant or sorcery spell with mana value 2 or less from your graveyard without paying its mana
//! cost. If that spell would be put into your graveyard, exile it instead.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHEAP_SPELL_IN_YOUR_GRAVEYARD: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        mana_value_at_most(2),
    ]),
);

pub static CARD: CardDef = Printed::SwordOfOnceAndFuture
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
                Modification::AddProtection(Protection::Colors(Colors::BLACK)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::AttachedTo,
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&sequence(&[
            surveil(you(), 2),
            may_cast_on(
                you(),
                CHEAP_SPELL_IN_YOUR_GRAVEYARD,
                &const { CastTerms::FREE.exiled_instead() },
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
