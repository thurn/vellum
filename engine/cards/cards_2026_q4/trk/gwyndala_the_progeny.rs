// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwyndala, the Progeny {1}{U}
//! Legendary Creature — Vau-N'Akat Advisor, 1/1
//!
//! When Gwyndala enters, create a colorless Equipment artifact token named Neuroflux Heirloom with
//! "Equipped creature gets +1/+1" and equip {2}. Attach it to Gwyndala.
//! {2}: Each Equipment token you control becomes a copy of target Equipment you control until end
//! of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Gwyndala, the Progeny
static HEIRLOOM: CardDef = Token::NeurofluxHeirloom
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

const EQUIPMENT: Filter = Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]);

pub static CARD: CardDef = Printed::GwyndalaTheProgeny
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &HEIRLOOM, 1),
            attach(those(), this()),
        ])),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::permanent(EQUIPMENT))
            .effect(&become_copy(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    yours(),
                    Filter::Token,
                ])),
                target(),
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&HEIRLOOM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GWYNDALA: &str = Card::GwyndalaTheProgeny;
    const EQUIPMENT: &str = Prop::Equipment;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Heirloom becomes a copy of another Equipment until the turn ends")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        EQUIPMENT,
                    ],
                )
                .hand(P0, &[GWYNDALA])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.casts(GWYNDALA),
                    Resolve,
                    Resolve,
                    ME.controls("Neuroflux Heirloom", 1),
                    ME.activates(GWYNDALA, 1),
                    ME.targets(EQUIPMENT),
                    Resolve,
                    ME.controls(EQUIPMENT, 2),
                    advance_to(2, TurnStep::Upkeep),
                    ME.controls(EQUIPMENT, 1),
                    ME.controls("Neuroflux Heirloom", 1),
                ]),
        ];
}
