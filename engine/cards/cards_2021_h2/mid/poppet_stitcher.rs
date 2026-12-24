// Generated from the card store by `just card header`: notes go below the end marker.
//! Poppet Stitcher {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! Whenever you cast an instant or sorcery spell, create a 2/2 black Zombie creature token with
//! decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
//! At the beginning of your upkeep, if you control three or more creature tokens, you may transform
//! this creature.
//!
//! Poppet Factory
//! Artifact
//!
//! Creature tokens you control lose all abilities and have base power and toughness 3/3.
//! At the beginning of your upkeep, you may transform this artifact.
// End of the generated card header.
// Provisional (unread 01347e5b119c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = card_with_shape(
    Card::PoppetStitcher,
    PrintedShape::PoppetStitcher,
    &[
        Printed::PoppetStitcher.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                .effect(&create_tokens(you(), &ZOMBIE_DECAYED, 1)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Token,
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ))
                .effect(&may(you(), &transform(this()))),
        ]),
        Printed::PoppetFactory.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ])),
                condition: None,
                modifications: &[
                    Modification::LoseAllAbilities,
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                ],
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&may(you(), &transform(this()))),
        ]),
    ],
)
.creating(&[&ZOMBIE_DECAYED]);
