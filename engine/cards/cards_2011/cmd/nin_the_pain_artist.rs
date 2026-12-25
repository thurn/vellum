// Generated from the card store by `just card header`: notes go below the end marker.
//! Nin, the Pain Artist {U}{R}
//! Legendary Creature — Vedalken Wizard, 1/1
//!
//! {X}{U}{R}, {T}: Nin deals X damage to target creature. That creature's controller draws X cards.
// End of the generated card header.
// Provisional (unread 6c6cfba7f56a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NinThePainArtist
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{U}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                },
                Effect::Draw {
                    player: controller_of(target()),
                    count: Amount::X,
                },
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
