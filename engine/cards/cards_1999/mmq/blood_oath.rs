// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Oath {3}{R}
//! Instant
//!
//! Choose a card type. Target opponent reveals their hand. Blood Oath deals 3 damage to that player
//! for each card of the chosen type revealed this way. (Artifact, battle, creature, enchantment,
//! instant, kindred, land, planeswalker, and sorcery are card types.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodOath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardType),
            reveal(hand_of(&target_player())),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Times(
                    3,
                    &Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        Filter::Chosen(ChosenKind::CardType),
                    )),
                ),
            },
        ]))])
    .card();
