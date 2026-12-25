// Generated from the card store by `just card header`: notes go below the end marker.
//! Glade Watcher {1}{G}
//! Creature — Elemental, 3/3
//!
//! Defender
//! Formidable — {G}: This creature can attack this turn as though it didn't have defender. Activate
//! only if creatures you control have total power 8 or greater.
// End of the generated card header.
// Provisional (unread a9c2b982e974, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GladeWatcher
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .only_if(&Condition::Compare(
            Amount::Power(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ))
        .effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        })])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
