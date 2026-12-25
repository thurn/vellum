// Generated from the card store by `just card header`: notes go below the end marker.
//! Admiral Brass, Unsinkable {2}{U}{B}{R}
//! Legendary Creature — Human Pirate, 3/3
//!
//! When Admiral Brass enters, mill four cards.
//! At the beginning of combat on your turn, you may return target Pirate creature card from your
//! graveyard to the battlefield with a finality counter on it. It has base power and toughness 4/4.
//! It gains haste until end of turn. (If a creature with a finality counter on it would die, exile
//! it instead.)
// End of the generated card header.
// Provisional (unread 7ef3e4ef28b7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::AdmiralBrassUnsinkable
    .abilities(&[
        when_enters(&mill(you(), 4)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &put_onto_battlefield(&PutOnto {
                        counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                        changed: &[Modification::SetBasePt(
                            &Amount::Fixed(4),
                            &Amount::Fixed(4),
                        )],
                        ..onto_battlefield(target())
                    }),
                ),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
