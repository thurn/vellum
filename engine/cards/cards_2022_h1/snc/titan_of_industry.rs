// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan of Industry {4}{G}{G}{G}
//! Creature — Elemental, 7/7
//!
//! Reach, trample
//! When this creature enters, choose two —
//! • Destroy target artifact or enchantment.
//! • Target player gains 5 life.
//! • Create a 4/4 green Rhino Warrior creature token.
//! • Put a shield counter on a creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Titan of Industry
static RHINO_WARRIOR: CardDef = Token::RhinoWarriorToken.card();

pub static CARD: CardDef = Printed::TitanOfIndustry
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::exactly(2),
            &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::AnyOf(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Types(Types::ENCHANTMENT),
                        ]),
                    )],
                ),
                Mode::new(&gain_life(target_player(), 5), &[TargetSpec::player()]),
                Mode::new(&create_tokens(you(), &RHINO_WARRIOR, 1), &[]),
                Mode::new(
                    &sequence(&[
                        choose(
                            you(),
                            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        add_counters(those(), CounterKind::Shield, 1),
                    ]),
                    &[],
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&RHINO_WARRIOR]);
