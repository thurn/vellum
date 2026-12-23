// Generated from the card store by `just card header`: notes go below the end marker.
//! Seifer Almasy {3}{R}
//! Legendary Creature — Human Knight, 3/4
//!
//! Whenever a creature you control attacks alone, it gains double strike until end of turn.
//! Fire Cross — Whenever Seifer Almasy deals combat damage to a player, you may cast target instant
//! or sorcery card with mana value 3 or less from your graveyard without paying its mana cost. If
//! that spell would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKS_ALONE: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(creature_you_control()),
    Players::You,
);

pub static CARD: CardDef = Printed::SeiferAlmasy
    .abilities(&[
        Ability::triggered(&ATTACKS_ALONE).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                mana_value_at_most(3),
                Filter::Whose(&Players::You),
            ])))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::FREE.exiled_instead() },
            )),
    ])
    .card();
