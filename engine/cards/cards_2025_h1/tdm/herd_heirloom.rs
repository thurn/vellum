// Generated from the card store by `just card header`: notes go below the end marker.
//! Herd Heirloom {1}{G}
//! Artifact
//!
//! {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
//! {T}: Until end of turn, target creature you control with power 4 or greater gains trample and
//! "Whenever this creature deals combat damage to a player, draw a card."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

const DRAWS: Ability =
    Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1));

pub static CARD: CardDef = Printed::HerdHeirloom
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&CREATURE_SPELLS),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                power_at_least(4),
                yours(),
            ])))
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[DRAWS])
    .card();
