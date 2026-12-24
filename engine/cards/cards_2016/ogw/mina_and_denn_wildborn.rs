// Generated from the card store by `just card header`: notes go below the end marker.
//! Mina and Denn, Wildborn {2}{R}{G}
//! Legendary Creature — Elf Ally, 4/4
//!
//! You may play an additional land on each of your turns.
//! {R}{G}, Return a land you control to its owner's hand: Target creature gains trample until end
//! of turn.
// End of the generated card header.
// Provisional (unread 21309bc6eb15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinaAndDennWildborn
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(
            mana("{R}{G}"),
            &[CostPart::return_to_hand(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
