// Generated from the card store by `just card header`: notes go below the end marker.
//! Freyalise, Llanowar's Fury {3}{G}{G}
//! Legendary Planeswalker — Freyalise, loyalty 3
//!
//! +2: Create a 1/1 green Elf Druid creature token with "{T}: Add {G}."
//! −2: Destroy target artifact or enchantment.
//! −6: Draw a card for each green creature you control.
//! Freyalise, Llanowar's Fury can be your commander.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Freyalise, Llanowar's Fury
static ELF_DRUID: CardDef = Token::ElfDruidToken
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

pub static CARD: CardDef = Printed::FreyaliseLlanowarsFury
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&create_tokens(you(), &ELF_DRUID, 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-6)).effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
        }),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&ELF_DRUID]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
