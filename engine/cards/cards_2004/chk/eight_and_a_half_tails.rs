// Generated from the card store by `just card header`: notes go below the end marker.
//! Eight-and-a-Half-Tails {W}{W}
//! Legendary Creature — Fox Cleric, 2/2
//!
//! {1}{W}: Target permanent you control gains protection from white until end of turn.
//! {1}: Target spell or permanent becomes white until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EightAndAHalfTails
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::Colors(
                    Colors::WHITE,
                ))],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::WHITE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Eight-and-a-Half-Tails turns its controller's creature spell white")
                .battlefield(
                    P0,
                    &[
                        Card::EightAndAHalfTails,
                        Card::Island,
                        Card::Island,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(Prop::Vanilla),
                    ME.activates(Card::EightAndAHalfTails, 1),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.colored(Zone::Stack, Prop::Vanilla, Colors::WHITE),
                    // It stays white as the permanent the spell becomes.
                    Resolve,
                    ME.colored(Zone::Battlefield, Prop::Vanilla, Colors::WHITE),
                ]),
        ];
}
