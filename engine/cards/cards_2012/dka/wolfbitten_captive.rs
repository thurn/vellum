// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfbitten Captive {G}
//! Creature — Human Werewolf, 1/1
//!
//! {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Krallenhorde Killer
//! Creature — Werewolf, 2/2
//!
//! {3}{G}: This creature gets +4/+4 until end of turn. Activate only once each turn.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (unread dd9c643a0418, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WolfbittenCaptive,
    PrintedShape::WolfbittenCaptive,
    &[
        Printed::WolfbittenCaptive.abilities(&[
            Ability::activated(Cost::mana(mana("{1}{G}")))
                .once_each_turn()
                .effect(&modify(
                    this(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ))
                .effect(&transform(this())),
        ]),
        Printed::KrallenhordeKiller.abilities(&[
            Ability::activated(Cost::mana(mana("{3}{G}")))
                .once_each_turn()
                .effect(&modify(
                    this(),
                    &[Modification::ModifyPt(4, 4)],
                    Duration::EndOfTurn,
                )),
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
