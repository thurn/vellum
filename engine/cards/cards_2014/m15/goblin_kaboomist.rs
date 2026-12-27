// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Kaboomist {1}{R}
//! Creature — Goblin Warrior, 1/2
//!
//! At the beginning of your upkeep, create a colorless artifact token named Land Mine with "{R},
//! Sacrifice this token: This token deals 2 damage to target attacking creature without flying."
//! Then flip a coin. If you lose the flip, this creature deals 2 damage to itself.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Goblin Kaboomist
static LAND_MINE: CardDef = Token::LandMine
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();

pub static CARD: CardDef = Printed::GoblinKaboomist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            create_tokens(you(), &LAND_MINE, 1),
            sequence(&[
                flip_coin(you()),
                if_then(
                    if_you_lose_the_flip(),
                    &Effect::DealDamage {
                        to: Recipients::Permanents(this()),
                        amount: Amount::Fixed(2),
                    },
                ),
            ]),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card()
    .creating(&[&LAND_MINE]);
