// Generated from the card store by `just card header`: notes go below the end marker.
//! Glorious Sunrise {3}{G}{G}
//! Enchantment
//!
//! At the beginning of combat on your turn, choose one —
//! • Creatures you control get +1/+1 and gain trample until end of turn.
//! • Target land gains "{T}: Add {G}{G}{G}" until end of turn.
//! • Draw a card if you control a creature with power 3 or greater.
//! • You gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloriousSunrise
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        &[
                            Modification::ModifyPt(1, 1),
                            Modification::AddKeywords(Keywords::TRAMPLE),
                        ],
                        Duration::EndOfTurn,
                    ),
                    &[],
                ),
                Mode::new(
                    &modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::Types(Types::LAND),
                    )],
                ),
                Mode::new(
                    &if_then(
                        Condition::Compare(
                            Amount::Count(&permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                                Filter::InZone(Zone::Battlefield),
                                power_at_least(3),
                            ]))),
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                        &draw(you(), 1),
                    ),
                    &[],
                ),
                Mode::new(&gain_life(you(), 3), &[]),
            ]),
        ),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 3))])
    .card();
