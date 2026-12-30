// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellie, Vengeful Hunter {1}{B}{R}
//! Legendary Creature — Human Survivor, 3/1
//!
//! Pay 2 life, Sacrifice another creature: Ellie deals 2 damage to target player and gains
//! indestructible until end of turn.
//! Partner—Survivors (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EllieVengefulHunter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::Life(2),
            CostPart::sacrifice_another(creature()),
        ]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Fixed(2),
            },
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Survivors")),
    ])
    .card();
