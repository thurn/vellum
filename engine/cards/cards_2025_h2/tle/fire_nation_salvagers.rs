// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Salvagers {3}{B}{B}
//! Creature — Human Soldier, 3/3
//!
//! Menace
//! When this creature enters, put a +1/+1 counter on target creature or Vehicle you control.
//! Whenever one or more creatures you control with counters on them deal combat damage to a player,
//! put target creature or Vehicle card from that player's graveyard onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (unread 4838b6e1330c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_any_counter(),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::FireNationSalvagers
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
