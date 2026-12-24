// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Reaper {1}{B}{B}
//! Creature — Zombie, 2/2
//!
//! Other Zombie creatures you control get +1/+1.
//! {2}{B}, {T}: Exile target creature card from a graveyard. Create a 2/2 black Zombie creature
//! token.
// End of the generated card header.
// Phase draft ebc4c03cf1cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Cemetery Reaper
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::CemeteryReaper
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_tokens(you(), &ZOMBIE, 1),
            ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);
