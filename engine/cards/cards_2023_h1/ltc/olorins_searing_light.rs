// Generated from the card store by `just card header`: notes go below the end marker.
//! Olórin's Searing Light {2}{R}{W}
//! Instant
//!
//! Each opponent exiles a creature with the greatest power among creatures that player controls.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard,
//! Olórin's Searing Light deals damage to each opponent equal to the power of the creature they
//! exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature with the greatest power among creatures that player controls".
const MIGHTIEST: Objects = permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::GreatestOfController(Stat::Power, Types::CREATURE),
    ]),
);

pub static CARD: CardDef = Printed::OlorinsSearingLight
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_opponent(),
            &choose(
                that_player(),
                MIGHTIEST,
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
        ),
        exile(those()),
        if_then(
            spell_mastery(),
            &for_each_player(
                each_opponent(),
                &Effect::DealDamage {
                    to: Recipients::Players(that_player()),
                    amount: Amount::Power(Objects::MovedForPlayer(&Players::ThatPlayer)),
                },
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(1, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
