// Generated from the card store by `just card header`: notes go below the end marker.
//! Extus, Oriq Overlord {1}{W}{B}{B}
//! Legendary Creature — Human Warlock, 2/4
//!
//! Double strike
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, return target nonlegendary
//! creature card from your graveyard to your hand.
//!
//! Awaken the Blood Avatar {6}{B}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may sacrifice any number of creatures. This spell
//! costs {2} less to cast for each creature sacrificed this way.
//! Each opponent sacrifices a creature of their choice. Create a 3/6 black and red Avatar creature
//! token with haste and "Whenever this token attacks, it deals 3 damage to each opponent."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Extus, Oriq Overlord // Awaken the Blood Avatar
static AVATAR: CardDef = Token::AvatarToken
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&deal_damage_to(each_opponent(), 3))])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::ExtusOriqOverlord,
    PrintedShape::ExtusOriqOverlord,
    &[
        Printed::ExtusOriqOverlord
            .keywords(Keywords::DOUBLE_STRIKE)
            .abilities(&[Ability::triggered(&Trigger::casts_or_copies(
                Players::You,
                instant_or_sorcery(),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    yours(),
                ]),
            ))
            .effect(&return_to_hand(target()))
            .magecraft()]),
        Printed::AwakenTheBloodAvatar
            .casting(&[CastingOption::ReducingSacrifice {
                filter: creature(),
                less: 2,
            }])
            .abilities(&[Ability::spell().effect(&sequence(&[
                sacrifice_chosen(each_opponent(), creature(), 1),
                create_tokens(you(), &AVATAR, 1),
            ]))]),
    ],
)
.creating(&[&AVATAR]);
