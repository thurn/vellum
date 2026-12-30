// Generated from the card store by `just card header`: notes go below the end marker.
//! Megatron, Tyrant {3}{R}{W}{B}
//! Legendary Artifact Creature — Robot, 7/5
//!
//! More Than Meets the Eye {1}{R}{W}{B} (You may cast this card converted for {1}{R}{W}{B}.)
//! Your opponents can't cast spells during combat.
//! At the beginning of each of your postcombat main phases, you may convert Megatron. If you do,
//! add {C} for each 1 life your opponents have lost this turn.
//!
//! Megatron, Destructive Force
//! Legendary Artifact — Vehicle, 4/5
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Whenever Megatron attacks, you may sacrifice another artifact. When you do, Megatron deals
//! damage equal to the sacrificed artifact's mana value to target creature. If excess damage would
//! be dealt to that creature this way, instead that damage is dealt to that creature's controller
//! and you convert Megatron.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{1}{R}{W}{B}"))];
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));

pub static CARD: CardDef = card_with_shape(
    Card::MegatronTyrant,
    PrintedShape::MegatronTyrant,
    &[
        Printed::MegatronTyrant
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::CastSpells(Filter::Any),
                    when: When::Never,
                })
                .only_if(&Condition::During {
                    turn: None,
                    point: TurnPoint::Phase(TurnPhase::Combat),
                }),
                Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You)).effect(
                    &sequence(&[
                        may(you(), &CONVERT),
                        if_then(
                            if_you_do(),
                            &add_mana_of_kind(
                                you(),
                                ManaColor::Colorless,
                                Amount::Tally(
                                    Players::EachOpponent,
                                    Tally::LifeLost,
                                    Span::ThisTurn,
                                ),
                            ),
                        ),
                    ]),
                ),
            ]),
        Printed::MegatronDestructiveForce
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::living_metal(),
                whenever_attacks(&sequence(&[
                    may(
                        you(),
                        &sacrifice_another(you(), Filter::Types(Types::ARTIFACT)),
                    ),
                    reflexive_carrying(Condition::Did, 2, &Amount::ManaValue(Objects::Sacrificed)),
                ])),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(&TargetSpec::creature())
                    .effect(&sequence(&[
                        Effect::Keyword(&KeywordEffect::ExcessToController {
                            to: target(),
                            amount: Amount::Carried,
                        }),
                        if_then(if_you_do(), &CONVERT),
                    ])),
            ]),
    ],
);
