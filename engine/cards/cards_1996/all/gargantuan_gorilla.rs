// Generated from the card store by `just card header`: notes go below the end marker.
//! Gargantuan Gorilla {4}{G}{G}{G}
//! Creature — Ape, 7/7
//!
//! At the beginning of your upkeep, you may sacrifice a Forest. If you sacrifice a snow Forest this
//! way, this creature gains trample until end of turn. If you don't sacrifice a Forest, sacrifice
//! this creature and it deals 7 damage to you.
//! {T}: This creature deals damage equal to its power to another target creature. That creature
//! deals damage equal to its power to this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GargantuanGorilla
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Forest), 1),
            ),
            // One branch on "if you do": a separate "if you don't" after the snow test would
            // read that instruction's outcome instead of the sacrifice's.
            if_else(
                if_you_do(),
                &if_then(
                    Condition::Is(Objects::Sacrificed, Filter::Supertypes(Supertypes::SNOW)),
                    &modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::TRAMPLE)],
                        Duration::EndOfTurn,
                    ),
                ),
                &sequence(&[sacrifice(this()), deal_damage_to(you(), 7)]),
            ),
        ])),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature().other())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Power(Objects::This),
                },
                damage_from(
                    target(),
                    &Recipients::Permanents(this()),
                    Amount::Power(target()),
                ),
            ])),
    ])
    .card();
