// Generated from the card store by `just card header`: notes go below the end marker.
//! In Too Deep {U}{U}
//! Enchantment — Aura
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Enchant creature, planeswalker, or Clue
//! Enchanted permanent is a colorless Clue artifact with "{2}, Sacrifice this artifact: Draw a
//! card" and loses all other abilities. (It's no longer a creature or planeswalker.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// What a static ability of the Aura does to the permanent it enchants.
const fn enchanted(modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications,
    }
}

pub static CARD: CardDef = Printed::InTooDeep
    .abilities(&[
        Ability::split_second(),
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
            Filter::Subtype(Subtype::Clue),
        ]))),
        Ability::static_ability(&enchanted(&[Modification::SetColors(Colors::NONE)])),
        Ability::static_ability(&enchanted(&[Modification::SetTypes(Types::ARTIFACT)])),
        Ability::static_ability(&enchanted(&[Modification::SetSubtype(Subtype::Clue)])),
        Ability::static_ability(&enchanted(&[
            Modification::LoseAllAbilities,
            Modification::grant(0),
        ])),
    ])
    // A Clue's "{2}, Sacrifice this artifact: Draw a card."
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEEP: &str = Card::InTooDeep;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // A creature that stops being one is a Clue, whose controller sacrifices it to draw.
        Scenario::new("a creature in too deep is a Clue that draws a card")
            .interaction(&[GIANT])
            .battlefield(
                P0,
                &[
                    GIANT,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[DEEP])
            .actions(&[
                ME.casts(DEEP),
                Resolve,
                ME.activates_granted(GIANT, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.has(Zone::Graveyard, GIANT, 1),
                ME.has(Zone::Graveyard, DEEP, 1),
            ]),
    ];
}
