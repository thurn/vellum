// Generated from the card store by `just card header`: notes go below the end marker.
//! Stingerquill Charm {B}{R}
//! Instant
//!
//! Choose one —
//! • Stingerquill Charm deals 3 damage to any target.
//! • Target creature gains first strike and deathtouch until end of turn.
//! • Create a 2/2 colorless Wizard Soldier creature token named Cadet. It gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stingerquill Charm
static CADET: CardDef = Token::Cadet.card();

pub static CARD: CardDef = Printed::StingerquillCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&deal_damage_to_any_target(3), &[TargetSpec::any_target()]),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &sequence(&[
                create_tokens(you(), &CADET, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&CADET]);
