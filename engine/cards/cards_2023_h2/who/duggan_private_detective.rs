// Generated from the card store by `just card header`: notes go below the end marker.
//! Duggan, Private Detective {2}{G}{U}
//! Legendary Creature — Human Detective, */*
//!
//! Duggan's power and toughness are each equal to the number of cards in your hand.
//! Whenever Duggan enters or attacks, investigate.
//! The Most Important Punch in History — {1}{G}, {T}: Duggan deals damage equal to twice its power
//! to another target creature. Activate only once.
// End of the generated card header.
// Provisional (unread c9e6390e7dfa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
static PAIRED_EFFECT_0: Effect = investigate();

pub static CARD: CardDef = Printed::DugganPrivateDetective
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&hand_of(&Players::You)),
                &Amount::Count(&hand_of(&Players::You)),
            )],
        }),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .activate_only_once()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(2, &Amount::Power(Objects::This)),
            }),
    ])
    .flavor_words(&[FlavorWord::new(3, "The Most Important Punch in History")])
    .card()
    .creating(&[&crate::tokens::CLUE]);
