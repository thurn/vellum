// Generated from the card store by `just card header`: notes go below the end marker.
//! Rot-Curse Rakshasa {1}{B}
//! Creature — Demon, 5/5
//!
//! Trample
//! Decayed (This creature can't block. When it attacks, sacrifice it at end of combat.)
//! Renew — {X}{B}{B}, Exile this card from your graveyard: Put a decayed counter on each of X
//! target creatures. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotCurseRakshasa
    .keywords(Keywords::TRAMPLE.union(Keywords::DECAYED))
    .abilities(&[
        Ability::decayed(1),
        Ability::decayed_sacrifice(),
        Ability::activated(Cost::of(
            mana("{X}{B}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::Decayed, 1)),
    ])
    // What a decayed counter gives its creature.
    .grants(&[Ability::decayed(1)])
    .flavor_words(&[FlavorWord::new(2, "Renew")])
    .card();
