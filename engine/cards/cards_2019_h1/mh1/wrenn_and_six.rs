// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrenn and Six {R}{G}
//! Legendary Planeswalker — Wrenn, loyalty 3
//!
//! +1: Return up to one target land card from your graveyard to your hand.
//! −1: Wrenn and Six deals 1 damage to any target.
//! −7: You get an emblem with "Instant and sorcery cards in your graveyard have retrace." (You may
//! cast instant and sorcery cards from your graveyard by discarding a land card in addition to
//! paying their other costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Instant and sorcery cards in your graveyard have retrace."
static EMBLEM: CardDef = card(
    "Wrenn and Six Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            instant_or_sorcery(),
            yours(),
            Filter::InZone(Zone::Graveyard),
        ])),
        condition: None,
        modifications: &[Modification::GrantRetrace],
    })])],
);

pub static CARD: CardDef = Printed::WrennAndSix
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), yours()]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
