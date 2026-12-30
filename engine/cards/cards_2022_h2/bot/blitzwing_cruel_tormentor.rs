// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitzwing, Cruel Tormentor {5}{B}
//! Legendary Artifact Creature — Robot, 6/5
//!
//! More Than Meets the Eye {3}{B} (You may cast this card converted for {3}{B}.)
//! At the beginning of your end step, target opponent loses life equal to the life that player lost
//! this turn. If no life is lost this way, convert Blitzwing.
//!
//! Blitzwing, Adaptive Assailant
//! Legendary Artifact — Vehicle, 3/5
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! At the beginning of combat on your turn, choose flying or indestructible at random. Blitzwing
//! gains that ability until end of turn.
//! Whenever Blitzwing deals combat damage to a player, convert it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, effect::ByChoice};

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{3}{B}"))];
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));

pub static CARD: CardDef = card_with_shape(
    Card::BlitzwingCruelTormentor,
    PrintedShape::BlitzwingCruelTormentor,
    &[
        Printed::BlitzwingCruelTormentor
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .target(&TargetSpec::opponent())
                    .effect(&sequence(&[
                        Effect::LoseLife {
                            player: target_player(),
                            amount: Amount::Tally(target_player(), Tally::LifeLost, Span::ThisTurn),
                        },
                        if_then(Condition::Not(&Condition::Did), &CONVERT),
                    ])),
            ]),
        Printed::BlitzwingAdaptiveAssailant
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                    .effect(&Effect::Keyword(&KeywordEffect::ModifyAtRandom(ByChoice {
                        objects: this(),
                        choices: &[
                            Modification::AddKeywords(Keywords::FLYING),
                            Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                        ],
                        duration: Duration::EndOfTurn,
                    }))),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&CONVERT),
            ])
            .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])]),
    ],
);
