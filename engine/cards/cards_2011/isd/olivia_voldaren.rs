// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia Voldaren {2}{B}{R}
//! Legendary Creature — Vampire, 3/3
//!
//! Flying
//! {1}{R}: Olivia Voldaren deals 1 damage to another target creature. That creature becomes a
//! Vampire in addition to its other types. Put a +1/+1 counter on Olivia Voldaren.
//! {3}{B}{B}: Gain control of target Vampire for as long as you control Olivia Voldaren.
// End of the generated card header.
// Provisional (unread 94bf84d92317, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OliviaVoldaren
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Vampire)],
                    Duration::Indefinite,
                ),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::activated(Cost::mana(mana("{3}{B}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vampire),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
    ])
    .card();
