// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Crusader Shuttle {4}
//! Artifact — Vehicle, 3/4
//!
//! Midnight Entity — Whenever this Vehicle attacks, defending player faces a villainous choice —
//! That player sacrifices a creature of their choice, or you gain control of a creature of your
//! choice that player controls until end of turn. If you gain control of a creature this way, tap
//! it, and it's attacking that player.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightCrusaderShuttle
    .abilities(&[
        whenever_attacks(&villainous_choice(
            defending_player(),
            &[
                sacrifice_chosen(defending_player(), creature(), 1),
                sequence(&[
                    choose(
                        you(),
                        permanents_controlled_by(&Players::DefendingPlayer, creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    modify(those(), &[Modification::Control], Duration::EndOfTurn),
                    Effect::Keyword(&KeywordEffect::Combat(CombatEffect::AttackAfterControl {
                        creatures: those(),
                        player: defending_player(),
                    })),
                ]),
            ],
        )),
        Ability::crew(2),
    ])
    .flavor_words(&[FlavorWord::new(0, "Midnight Entity")])
    .card();
