// Generated from the card store by `just card header`: notes go below the end marker.
//! Kogla, the Titan Ape {3}{G}{G}{G}
//! Legendary Creature — Ape, 7/6
//!
//! When Kogla enters, it fights up to one target creature you don't control.
//! Whenever Kogla attacks, destroy target artifact or enchantment defending player controls.
//! {1}{G}: Return target Human you control to its owner's hand. Kogla gains indestructible until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoglaTheTitanApe
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(this(), target())),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .that_player_controls(),
            )
            .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                return_to_hand(target()),
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(0, Reference::It), (1, Reference::Name)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
