// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorned Villager {1}{G}
//! Creature — Human Werewolf, 1/1
//!
//! {T}: Add {G}.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Moonscarred Werewolf
//! Creature — Werewolf, 2/2
//!
//! Vigilance
//! {T}: Add {G}{G}.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread d51b12de692a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ScornedVillager,
    PrintedShape::ScornedVillager,
    &[
        Printed::ScornedVillager.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::MoonscarredWerewolf
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2)),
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
