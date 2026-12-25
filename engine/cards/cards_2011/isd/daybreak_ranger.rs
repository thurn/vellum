// Generated from the card store by `just card header`: notes go below the end marker.
//! Daybreak Ranger {2}{G}
//! Creature — Human Archer Ranger Werewolf, 2/2
//!
//! {T}: This creature deals 2 damage to target creature with flying.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Nightfall Predator
//! Creature — Werewolf, 4/4
//!
//! {R}, {T}: This creature fights target creature. (Each deals damage equal to its power to the
//! other.)
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread 26fbb991728e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DaybreakRanger,
    PrintedShape::DaybreakRanger,
    &[
        Printed::DaybreakRanger.abilities(&[
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FLYING),
                    ]),
                ))
                .effect(&Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::NightfallPredator.abilities(&[
            Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
                .target(&TargetSpec::creature())
                .effect(&fight(this(), target())),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Most(
                        Players::EachPlayer,
                        &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&transform(this())),
        ]),
    ],
);
