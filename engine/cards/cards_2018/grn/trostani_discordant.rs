// Generated from the card store by `just card header`: notes go below the end marker.
//! Trostani Discordant {3}{G}{W}
//! Legendary Creature — Dryad, 1/4
//!
//! Other creatures you control get +1/+1.
//! When Trostani enters, create two 1/1 white Soldier creature tokens with lifelink.
//! At the beginning of your end step, each player gains control of all creatures they own.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Trostani Discordant
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

const ALL_CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::TrostaniDiscordant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        when_enters(&create_tokens(you(), &SOLDIER, 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&for_each_object(
            ALL_CREATURES,
            &modify(
                Objects::Each,
                &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
                Duration::Indefinite,
            ),
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
