// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Cryptic Dreams {5}{U}{U}{U}
//! Legendary Creature — Spirit, 3/3
//!
//! Myojin of Cryptic Dreams enters with an indestructible counter on it if you cast it from your
//! hand.
//! Remove an indestructible counter from Myojin of Cryptic Dreams: Copy target permanent spell you
//! control three times. (The copies become tokens.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyojinOfCrypticDreams
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Indestructible,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(
            CounterKind::Indestructible,
        )]))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&Effect::CopySpell {
            spells: target(),
            count: Amount::Fixed(3),
            except: None,
            new_targets: false,
            controller: Players::You,
        }),
    ])
    .card();
