// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Relic Seeker {4}{B}{G}
//! Legendary Planeswalker — Vraska, loyalty 6
//!
//! +2: Create a 2/2 black Pirate creature token with menace.
//! −3: Destroy target artifact, creature, or enchantment. Create a Treasure token. (It's an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! −10: Target player's life total becomes 1.
// End of the generated card header.
// Provisional (unread c812d8b9f5f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vraska, Relic Seeker
use crate::tokens::TREASURE;
static PIRATE: CardDef = Token::PirateToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::VraskaRelicSeeker
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&create_tokens(you(), &PIRATE, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&sequence(&[
                destroy(target()),
                create_tokens(you(), &TREASURE, 1),
            ])),
        Ability::activated(Cost::loyalty(-10))
            .target(&TargetSpec::player())
            .effect(&set_life(target_player(), Amount::Fixed(1))),
    ])
    .card()
    .creating(&[&PIRATE, &TREASURE]);
