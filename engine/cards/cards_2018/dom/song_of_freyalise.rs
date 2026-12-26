// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of Freyalise {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Until your next turn, creatures you control gain "{T}: Add one mana of any color."
//! III — Put a +1/+1 counter on each creature you control. Those creatures gain vigilance, trample,
//! and indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::SongOfFreyalise
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&modify(
            permanents(YOUR_CREATURES),
            &[Modification::grant(0)],
            Duration::UntilYourNextTurn,
        )),
        Ability::chapter(3).effect(&sequence(&[
            add_counters(permanents(YOUR_CREATURES), CounterKind::PlusOne, 1),
            modify(
                permanents(YOUR_CREATURES),
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
