// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiked Corridor {3}{R}
//! Enchantment — Room
//!
//! When you unlock this door, create three 1/1 red Devil creature tokens with "When this token
//! dies, it deals 1 damage to any target."
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Torture Pit {3}{R}
//! Enchantment — Room
//!
//! If a source you control would deal noncombat damage to an opponent, it deals that much damage
//! plus 2 instead.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (unread 1e14d4444ee8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spiked Corridor // Torture Pit
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef =
    room(&doors(
        Card::SpikedCorridorTorturePit,
        &halves(
            Printed::SpikedCorridor
                .abilities(&[Ability::triggered(&Trigger::UNLOCKS_THIS_DOOR)
                    .effect(&create_tokens(you(), &DEVIL, 3))])
                .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]),
            Printed::TorturePit
                .abilities(&[Ability::replacing(&damage_plus(
                    &const {
                        DamageMatch {
                            source: Filter::Whose(&Players::You),
                            to: Some(Recipients::Players(Players::EachOpponent)),
                            combat: Some(false),
                        }
                    },
                    2,
                ))])
                .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]),
        ),
    ))
    .creating(&[&DEVIL]);
