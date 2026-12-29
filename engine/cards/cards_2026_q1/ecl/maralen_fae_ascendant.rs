// Generated from the card store by `just card header`: notes go below the end marker.
//! Maralen, Fae Ascendant {2}{B}{G}{U}
//! Legendary Creature — Elf Faerie Noble, 4/5
//!
//! Flying
//! Whenever Maralen or another Elf or Faerie you control enters, exile the top two cards of target
//! opponent's library.
//! Once each turn, you may cast a spell with mana value less than or equal to the number of Elves
//! and Faeries you control from among cards exiled with Maralen this turn without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// An Elf or Faerie, which a creature that is both is once.
const ELF_OR_FAERIE: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Subtype(Subtype::Faerie),
    ]),
    yours(),
]);

/// "Whenever Maralen or another Elf or Faerie you control enters".
const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(ELF_OR_FAERIE),
);

/// "Once each turn, you may cast a spell with mana value less than or equal to the number of Elves
/// and Faeries you control from among cards exiled with Maralen this turn without paying its mana
/// cost."
static CAST_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LinkedCast(&LinkedCast {
        this_turn: true,
        max: Some(&Amount::Count(&permanents(ELF_OR_FAERIE))),
        once: true,
        free: true,
        ..LinkedCast::PLAIN
    }),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MaralenFaeAscendant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&exile_linked(top_of_library(&target_player(), 2))),
        Ability::rule_change(&CAST_EXILED),
    ])
    .card();
