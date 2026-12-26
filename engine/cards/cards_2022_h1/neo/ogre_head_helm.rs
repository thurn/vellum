// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre-Head Helm {1}{R}
//! Artifact Creature — Equipment Ogre, 2/2
//!
//! Equipped creature gets +2/+2.
//! Whenever this creature or equipped creature deals combat damage to a player, you may sacrifice
//! it. If you do, discard your hand, then draw three cards.
//! Reconfigure {3} ({3}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "This creature or equipped creature deals combat damage to a player".
static EQUIPPED_HITS: Trigger =
    Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player);
static HITS: Trigger = Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.also(&EQUIPPED_HITS);

pub static CARD: CardDef = Printed::OgreHeadHelm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&HITS).effect(&sequence(&[
            may(you(), &sacrifice(Objects::TriggeredOn)),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::Discard {
                        player: you(),
                        count: Amount::Count(&hand_of(&Players::You)),
                    },
                    draw(you(), 3),
                ]),
            ),
        ])),
        Ability::reconfigure_attach(mana("{3}")),
        Ability::reconfigure_unattach(mana("{3}")),
    ])
    .card();
