// Generated from the card store by `just card header`: notes go below the end marker.
//! Heraldic Banner {3}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! Creatures you control of the chosen color get +1/+0.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldicBanner
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::Color),
                ]),
            },
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANNER: &str = Card::HeraldicBanner;
    const GOBLIN: &str = Card::RagingGoblin;
    const MOTHER: &str = Card::MotherOfRunes;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Heraldic Banner buffs red creatures and taps for red mana")
                .interaction(&[GOBLIN, MOTHER, BOLT])
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, GOBLIN, MOTHER],
                )
                .hand(P0, &[BANNER, BOLT])
                .actions(&[
                    ME.casts(BANNER),
                    Resolve,
                    ME.chooses_color(Colors::RED),
                    ME.pt(GOBLIN, 2, 1),
                    ME.pt(MOTHER, 1, 1),
                    ME.casts(BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
