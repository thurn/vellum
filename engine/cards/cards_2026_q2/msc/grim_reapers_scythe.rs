// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Reaper's Scythe {2}{B}
//! Legendary Artifact
//!
//! Whenever one or more creature cards leave your graveyard, create a 2/2 black Zombie creature
//! token.
//! {3}{B}, {T}, Sacrifice two creatures: Return target creature card from your graveyard to the
//! battlefield with a finality counter on it. Activate only as a sorcery. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (unread e75c1fccf293, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grim Reaper's Scythe
use vellum_card::PutOnto;
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef =
    Printed::GrimReapersScythe
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&create_tokens(you(), &ZOMBIE, 1)),
            Ability::activated(Cost::of(
                mana("{3}{B}"),
                &[
                    CostPart::TAP,
                    CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 2),
                ],
            ))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        ])
        .card()
        .creating(&[&ZOMBIE]);
