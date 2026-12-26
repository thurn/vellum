// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerer Class {U}{R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, draw two cards, then discard two cards.
//! {U}{R}: Level 2
//! Creatures you control have "{T}: Add {U} or {R}. Spend this mana only to cast an instant or
//! sorcery spell or to gain a Class level."
//! {3}{U}{R}: Level 3
//! Whenever you cast an instant or sorcery spell, that spell deals damage to each opponent equal to
//! the number of instant and sorcery spells you've cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INSTANT_OR_SORCERY: Filter = instant_or_sorcery();

const BLUE_OR_RED: ManaSet = ManaSet {
    colors: 1 << ManaColor::Blue.index() | 1 << ManaColor::Red.index(),
    amount: 1,
};

static INSTANTS_SORCERIES_AND_LEVELS: ManaRestriction = ManaRestriction {
    cast: INSTANT_OR_SORCERY,
    from: vellum_card::ZoneSet::ALL,
    also: AlsoPays::ClassLevel,
    rider: None,
};

pub static CARD: CardDef = Printed::SorcererClass
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 2)])),
        Ability::level(2, Cost::mana(mana("{U}{R}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{3}{U}{R}"))),
        // The spells are counted as this resolves, so one cast in response counts too.
        Ability::triggered(&Trigger::casts(Players::You, INSTANT_OR_SORCERY))
            .at_class_level(3)
            .effect(&damage_from(
                Objects::TriggeredOn,
                &Recipients::Players(each_opponent()),
                Amount::Tally(
                    Players::You,
                    Tally::SpellsCastMatching(&INSTANT_OR_SORCERY),
                    Span::ThisTurn,
                ),
            )),
    ])
    .grants(&[Ability::tap_for_mana(BLUE_OR_RED).spent_only(&INSTANTS_SORCERIES_AND_LEVELS)])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SORCERER: &str = Card::SorcererClass;
    const SHOCK: &str = Card::Shock;
    const COUNTER: &str = Prop::Instant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Creatures pay for Sorcerer Class's level 3, and Shock then deals 1 more")
            .interaction(&[SHOCK])
            .battlefield(
                P0,
                &[
                    SORCERER,
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SHOCK])
            .actions(&[
                ME.activates(SORCERER, 1),
                Resolve,
                ME.activates(SORCERER, 3),
                Resolve,
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                // Eight mana in all, of which the creatures made two.
                ME.tapped(Prop::Vanilla, 1),
                ME.tapped(Prop::Flier, 1),
                Resolve,
                THEM.life(19),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Sorcerer Class's mana casts no creature spell")
            .battlefield(
                P0,
                &[
                    SORCERER,
                    Prop::GreenCreature,
                    Prop::ColorlessCreature,
                    Card::Island,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.activates(SORCERER, 1),
                Resolve,
                ME.deciding(DecisionKind::Priority, 1),
            ]),
        Scenario::new("A countered spell still deals Sorcerer Class's damage")
            .interaction(&[SHOCK])
            .battlefield(
                P0,
                &[
                    SORCERER,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[SHOCK])
            .hand(P1, &[COUNTER])
            .actions(&[
                ME.activates(SORCERER, 1),
                Resolve,
                ME.activates(SORCERER, 3),
                Resolve,
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                THEM.casts(COUNTER),
                Resolve,
                ME.has(Zone::Graveyard, SHOCK, 1),
                THEM.life(19),
            ]),
    ];
}
