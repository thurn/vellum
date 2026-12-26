// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid Class {1}{G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Landfall — Whenever a land you control enters, you gain 1 life.
//! {2}{G}: Level 2
//! You may play an additional land on each of your turns.
//! {4}{G}: Level 3
//! When this Class becomes level 3, target land you control becomes a creature with haste and "This
//! creature's power and toughness are each equal to the number of lands you control." It's still a
//! land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const YOUR_LANDS: Filter = Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::DruidClass
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::A(YOUR_LANDS)))
            .landfall()
            .effect(&gain_life(you(), 1)),
        Ability::level(2, Cost::mana(mana("{2}{G}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{4}{G}"))),
        Ability::becomes_class_level::<3>()
            .target(&TargetSpec::permanent(YOUR_LANDS))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::grant(0),
                    ],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[Wording::of(4).refers(&[(1, Reference::It)])])
    // An ability that an effect gives is no characteristic-defining one (see CR 604.3a), so it
    // sets the base power and toughness as other effects do.
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetBasePt(
            &Amount::Count(&permanents(YOUR_LANDS)),
            &Amount::Count(&permanents(YOUR_LANDS)),
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLASS: &str = Card::DruidClass;

    pub const SCENARIOS: &[Scenario] = &[
        // The land's size is counted anew as each land enters.
        Scenario::new("Druid Class makes a land that grows with the lands its controller controls")
            .battlefield(P0, &[CLASS])
            .permanents(P0, &[Permanent::new(Card::Forest); 8])
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.activates(CLASS, 1),
                Resolve,
                ME.activates(CLASS, 3),
                Resolve,
                Resolve,
                ME.pt(Card::Forest, 8, 8),
                ME.plays(Card::Island),
                ME.pt(Card::Forest, 9, 9),
            ]),
    ];
}
