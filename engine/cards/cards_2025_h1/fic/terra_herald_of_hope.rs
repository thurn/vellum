// Generated from the card store by `just card header`: notes go below the end marker.
//! Terra, Herald of Hope {R}{W}{B}
//! Legendary Creature — Human Wizard Warrior, 3/3
//!
//! Trance — At the beginning of combat on your turn, mill two cards. Terra gains flying until end
//! of turn.
//! Whenever Terra deals combat damage to a player, you may pay {2}. When you do, return target
//! creature card with power 3 or less from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread 223babb5cdba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TerraHeraldOfHope
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                mill(you(), 2),
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(3),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .flavor_words(&[FlavorWord::new(0, "Trance")])
    .card();
