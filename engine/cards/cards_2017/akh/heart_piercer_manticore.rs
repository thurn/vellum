// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart-Piercer Manticore {2}{R}{R}
//! Creature — Manticore, 4/3
//!
//! When this creature enters, you may sacrifice another creature. When you do, this creature deals
//! damage equal to that creature's power to any target.
//! Embalm {5}{R} ({5}{R}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Manticore with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HeartPiercerManticore
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive_carrying(Condition::Did, 1, &Amount::Power(Objects::Sacrificed)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
        Ability::embalm(mana("{5}{R}"), 0),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .excepts(&[EMBALMED])
    .card();
