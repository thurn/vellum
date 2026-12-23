// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidequest: Play Blitzball {2}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, target creature you control gets +2/+0 until end of
//! turn.
//! At the end of combat on your turn, if a player was dealt 6 or more combat damage this turn,
//! transform this enchantment, then attach it to a creature you control.
//!
//! World Champion, Celestial Weapon
//! Legendary Artifact — Equipment
//!
//! Double Overdrive — Equipped creature gets +2/+0 and has double strike.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEALT_SIX: Condition = Condition::Compare(
    Amount::Most(
        Players::EachPlayer,
        &Amount::Tally(you(), Tally::CombatDamageTaken, Span::ThisTurn),
    ),
    Comparison::AtLeast,
    Amount::Fixed(6),
);

pub static CARD: CardDef = card_with_shape(
    Card::SidequestPlayBlitzball,
    PrintedShape::SidequestPlayBlitzball,
    &[
        Printed::SidequestPlayBlitzball.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .target(&TargetSpec::permanent(creature_you_control()))
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                )),
            Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::You))
                .only_if(&DEALT_SIX)
                .effect(&sequence(&[
                    transform(this()),
                    choose(
                        you(),
                        permanents(creature_you_control()),
                        Prompt::new(Purpose::Attach).most(1),
                    ),
                    attach(this(), those()),
                ])),
        ]),
        Printed::WorldChampionCelestialWeapon.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                ],
            }),
            Ability::equip(mana("{3}")),
        ]),
    ],
);
