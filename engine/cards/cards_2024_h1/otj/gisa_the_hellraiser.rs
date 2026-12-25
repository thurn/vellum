// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisa, the Hellraiser {3}{B}{B}
//! Legendary Creature — Human Warlock, 4/4
//!
//! Ward—{2}, Pay 2 life.
//! Skeletons and Zombies you control get +1/+1 and have menace.
//! Whenever you commit a crime, create two tapped 2/2 blue and black Zombie Rogue creature tokens.
//! This ability triggers only once each turn. (Targeting opponents, anything they control, and/or
//! cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE_ROGUE: CardDef = Token::ZombieRogueToken.card();

pub static CARD: CardDef = Printed::GisaTheHellraiser
    .abilities(&[
        Ability::ward(Cost::of(mana("{2}"), &[CostPart::Life(2)])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Skeleton),
                    Filter::Subtype(Subtype::Zombie),
                ]),
                yours(),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .effect(&create_tapped_tokens(you(), &ZOMBIE_ROGUE, 2))
            .triggers_once_each_turn(),
    ])
    .card()
    .creating(&[&ZOMBIE_ROGUE]);
