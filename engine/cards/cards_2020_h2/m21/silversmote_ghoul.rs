// Generated from the card store by `just card header`: notes go below the end marker.
//! Silversmote Ghoul {2}{B}
//! Creature — Zombie Vampire, 3/1
//!
//! At the beginning of your end step, if you gained 3 or more life this turn, return this card from
//! your graveyard to the battlefield tapped.
//! {1}{B}, Sacrifice this creature: Draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilversmoteGhoul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, you()))
            .in_graveyard()
            .only_if(&you_gained_life_at_least(3))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHOUL: &str = Card::SilversmoteGhoul;
    const SWORDS: &str = Card::SwordsToPlowshares;
    const BOLT: &str = Card::LightningBolt;
    const CRYPT: &str = Card::TormodsCrypt;

    const THREE_LIFE: &[&str] = &[Card::Plains, Prop::Flier];
    const TWO_LIFE: &[&str] = &[Card::Plains, Prop::Vanilla];

    const fn gain_from_exile(name: &'static str, battlefield: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .interaction(&[SWORDS])
            .graveyard(P0, &[GHOUL])
            .battlefield(P0, battlefield)
            .hand(P0, &[SWORDS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        gain_from_exile("Three life returns the Ghoul tapped", THREE_LIFE).actions(&[
            ME.casts(SWORDS),
            Resolve,
            ME.life(23),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.tapped(GHOUL, 1),
        ]),
        gain_from_exile("Two life is below the Ghoul's threshold", TWO_LIFE).actions(&[
            ME.casts(SWORDS),
            Resolve,
            ME.life(22),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.has(Zone::Graveyard, GHOUL, 1),
        ]),
        Scenario::new("An opponent gaining three life does not return the Ghoul")
            .interaction(&[SWORDS])
            .graveyard(P0, &[GHOUL])
            .battlefield(P0, &[Card::Plains])
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[SWORDS])
            .actions(&[
                ME.casts(SWORDS),
                Resolve,
                THEM.life(23),
                ME.life(20),
                advance_to(1, TurnStep::End),
                stack(0),
                ME.has(Zone::Graveyard, GHOUL, 1),
            ]),
        gain_from_exile(
            "Three life on an opponent's turn leaves the Ghoul in the graveyard",
            THREE_LIFE,
        )
        .at(2, P1, TurnStep::PostcombatMain)
        .actions(&[
            ME.casts(SWORDS),
            ME.life(23),
            advance_to(2, TurnStep::End),
            stack(0),
            ME.has(Zone::Graveyard, GHOUL, 1),
        ]),
        Scenario::new("Four life gained returns the Ghoul despite losing six")
            .interaction(&[SWORDS, BOLT])
            .graveyard(P0, &[GHOUL])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Prop::Vanilla, Prop::Vanilla],
            )
            .hand(P0, &[SWORDS, SWORDS])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P1, &[BOLT, BOLT])
            .actions(&[
                ME.casts(SWORDS),
                Resolve,
                ME.casts(SWORDS),
                Resolve,
                ME.life(24),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(18),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.tapped(GHOUL, 1),
            ]),
        gain_from_exile(
            "Exiling the Ghoul before the end step prevents its trigger",
            THREE_LIFE,
        )
        .interaction(&[SWORDS, CRYPT])
        .battlefield(P1, &[CRYPT])
        .actions(&[
            ME.casts(SWORDS),
            Resolve,
            ME.life(23),
            ME.passes(),
            THEM.activates(CRYPT, 0),
            THEM.targets_player(ME),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.has(Zone::Exile, GHOUL, 1),
        ]),
        gain_from_exile(
            "Gaining three life during the end step is too late",
            THREE_LIFE,
        )
        .at(1, P0, TurnStep::PostcombatMain)
        .actions(&[
            advance_to(1, TurnStep::End),
            ME.casts(SWORDS),
            Resolve,
            ME.life(23),
            stack(0),
            ME.has(Zone::Graveyard, GHOUL, 1),
        ]),
        Scenario::new("Sacrificing the Ghoul draws a card")
            .battlefield(P0, &[GHOUL, Card::Swamp, Card::Island])
            .actions(&[
                ME.activates(GHOUL, 1),
                ME.has(Zone::Graveyard, GHOUL, 1),
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Life gained before the Ghoul left your hand still counts")
            .interaction(&[SWORDS])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Flier,
                ],
            )
            .hand(P0, &[GHOUL, SWORDS])
            .actions(&[
                ME.casts(SWORDS),
                Resolve,
                ME.life(23),
                ME.casts(GHOUL),
                Resolve,
                ME.activates(GHOUL, 1),
                Resolve,
                ME.has(Zone::Graveyard, GHOUL, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.tapped(GHOUL, 1),
            ]),
    ];
}
