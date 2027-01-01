// Generated from the card store by `just card header`: notes go below the end marker.
//! Huntmaster of the Fells {2}{R}{G}
//! Creature — Human Werewolf, 2/2
//!
//! Whenever this creature enters or transforms into Huntmaster of the Fells, create a 2/2 green
//! Wolf creature token and you gain 2 life.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Ravager of the Fells
//! Creature — Werewolf, 4/4
//!
//! Trample
//! Whenever this creature transforms into Ravager of the Fells, it deals 2 damage to target
//! opponent or planeswalker and 2 damage to up to one target creature that player or that
//! planeswalker's controller controls.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
use vellum_card::Subject;

static WOLF: CardDef = Token::WolfToken.card();

/// "Target opponent or planeswalker" and "up to one target creature that player or that
/// planeswalker's controller controls".
const TARGETS: &[TargetSpec] = &[
    TargetSpec::one(
        TargetKind::PermanentOrOpponent,
        Filter::Types(Types::PLANESWALKER),
    ),
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
        .controlled_with_target(0),
];

pub static CARD: CardDef = card_with_shape(
    Card::HuntmasterOfTheFells,
    PrintedShape::HuntmasterOfTheFells,
    &[
        Printed::HuntmasterOfTheFells.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::EntersOrTransformsInto,
                Subject::This,
            ))
            .effect(&sequence(&[
                create_tokens(you(), &WOLF, 1),
                gain_life(you(), 2),
            ])),
            werewolf_front(),
        ]),
        Printed::RavagerOfTheFells
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::triggered(&Trigger::of(TriggerEvent::Transforms, Subject::This))
                    .targeting(TARGETS)
                    .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                        from: this(),
                        parts: &[
                            (Recipients::target(SpecIx::new(0)), Amount::Fixed(2)),
                            (Recipients::Permanents(nth_target(1)), Amount::Fixed(2)),
                        ],
                    })),
                werewolf_back(),
            ]),
    ],
)
.creating(&[&WOLF]);
