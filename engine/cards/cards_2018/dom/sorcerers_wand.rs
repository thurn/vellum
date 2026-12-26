// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerer's Wand {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}: This creature deals 1 damage to target player or planeswalker. If
//! this creature is a Wizard, it deals 2 damage instead."
//! Equip {3}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcerersWand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::Name), (3, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&if_else(
            Condition::Is(this(), Filter::Subtype(Subtype::Wizard)),
            &deal_damage_to_any_target(2),
            &deal_damage_to_any_target(1),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAND: &str = Card::SorcerersWand;
    const WIZARD: &str = Card::NabanDeanOfIteration;
    const STRIKE: &str = Card::LightningStrike;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A Wizard killed in response still deals two with Sorcerer's Wand")
            .interaction(&[WIZARD, STRIKE])
            .battlefield(
                P0,
                &[WAND, WIZARD, Card::Island, Card::Island, Card::Island],
            )
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[STRIKE])
            .actions(&[
                ME.activates(WAND, 1),
                Resolve,
                ME.activates_granted(WIZARD, 0),
                ME.targets_player(THEM),
                THEM.casts(STRIKE),
                THEM.targets(WIZARD),
                Resolve,
                ME.has(Zone::Graveyard, WIZARD, 1),
                THEM.life(18),
            ]),
        Scenario::new("The non-Wizard holding Sorcerer's Wand gains life from its one damage")
            .interaction(&[Card::VampireNighthawk])
            .battlefield(
                P0,
                &[
                    WAND,
                    Card::VampireNighthawk,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(WAND, 1),
                Resolve,
                ME.activates_granted(Card::VampireNighthawk, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.life(21),
            ]),
        Scenario::new("A Wizard with Sorcerer's Wand deals two to a planeswalker")
            .interaction(&[WIZARD])
            .battlefield(
                P0,
                &[WAND, WIZARD, Card::Island, Card::Island, Card::Island],
            )
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.activates(WAND, 1),
                Resolve,
                ME.activates_granted(WIZARD, 0),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.has_loyalty(Prop::Planeswalker, 1),
            ]),
        Scenario::new("A non-Wizard with Sorcerer's Wand deals one to a planeswalker")
            .battlefield(
                P0,
                &[
                    WAND,
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.activates(WAND, 1),
                Resolve,
                ME.activates_granted(Prop::GreenCreature, 0),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.has_loyalty(Prop::Planeswalker, 2),
            ]),
    ];
}
