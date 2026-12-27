// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsidian Fireheart {1}{R}{R}{R}
//! Creature — Elemental, 4/4
//!
//! {1}{R}{R}: Put a blaze counter on target land without a blaze counter on it. For as long as that
//! land has a blaze counter on it, it has "At the beginning of your upkeep, this land deals 1
//! damage to you." (The land continues to burn after this creature has left the battlefield.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsidianFireheart
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&with_counter(CounterKind::Blaze)),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Blaze, 1),
            modify(
                target(),
                &[Modification::grant(0)],
                Duration::WhileAffectedHas(CounterKind::Blaze),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Land)),
        (2, Reference::It),
        (4, Reference::Name),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 1)),
    ])
    .card();
