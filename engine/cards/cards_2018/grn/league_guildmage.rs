// Generated from the card store by `just card header`: notes go below the end marker.
//! League Guildmage {U}{R}
//! Creature — Human Wizard, 2/2
//!
//! {3}{U}, {T}: Draw a card.
//! {X}{R}, {T}: Copy target instant or sorcery spell you control with mana value X. You may choose
//! new targets for the copy.
// End of the generated card header.
// Provisional (unread 18b2897fb88b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeagueGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{X}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[
                    instant_or_sorcery(),
                    Filter::Whose(&Players::You),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();
