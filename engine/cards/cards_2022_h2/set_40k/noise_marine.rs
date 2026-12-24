// Generated from the card store by `just card header`: notes go below the end marker.
//! Noise Marine {4}{R}
//! Creature — Astartes Warrior, 3/2
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Sonic Blaster — When this creature enters, it deals damage equal to the number of spells you've
//! cast this turn to any target.
// End of the generated card header.
// Provisional (unread 3157e448495b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::NoiseMarine
    .abilities(&[
        Ability::cascade(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Sonic Blaster")])
    .card();
