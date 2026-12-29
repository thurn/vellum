// Generated from the card store by `just card header`: notes go below the end marker.
//! End of the Hunt {1}{B}
//! Sorcery
//!
//! Target opponent exiles a creature or planeswalker they control with the greatest mana value
//! among creatures and planeswalkers they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Types = Types::CREATURE.union(Types::PLANESWALKER);

const GREATEST: Filter = Filter::All(&[
    Filter::Types(CREATURE_OR_PLANESWALKER),
    Filter::GreatestOfController(Stat::ManaValue, CREATURE_OR_PLANESWALKER),
]);

pub static CARD: CardDef = Printed::EndOfTheHunt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), GREATEST),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    // Token printings as made by: Doomed Traveler
    use crate::prelude::*;

    const LANDS: &[&str] = &[Card::Swamp, Card::Swamp];
    const SPELL: &[&str] = &[Card::EndOfTheHunt];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the opponent chooses between a tied creature and planeswalker")
            .hand(P0, SPELL)
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::Flier, Prop::Shielded, Prop::Planeswalker])
            .actions(&[
                ME.casts(Card::EndOfTheHunt),
                Resolve,
                THEM.picks(Prop::Planeswalker),
                THEM.has(Zone::Exile, Prop::Planeswalker, 1),
                THEM.controls(Prop::Shielded, 1),
                THEM.controls(Prop::Flier, 1),
            ]),
        Scenario::new("an opponent with no creature or planeswalker exiles nothing")
            .hand(P0, SPELL)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Flier])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(Card::EndOfTheHunt),
                Resolve,
                ME.has(Zone::Graveyard, Card::EndOfTheHunt, 1),
                ME.controls(Prop::Flier, 1),
                THEM.controls(Card::Island, 1),
            ]),
        Scenario::new("exiling a creature is neither its death nor a sacrifice")
            .interaction(&[Card::DoomedTraveler, Card::MayhemDevil])
            .hand(P0, SPELL)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::MayhemDevil])
            .battlefield(P1, &[Card::DoomedTraveler])
            .actions(&[
                ME.casts(Card::EndOfTheHunt),
                Resolve,
                THEM.has(Zone::Exile, Card::DoomedTraveler, 1),
                THEM.controls(Token::SpiritToken.name, 0),
                THEM.life(20),
                ME.life(20),
            ]),
        Scenario::new("another opponent's greater permanent is not counted")
            .seats(3)
            .hand(P0, SPELL)
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Shielded])
            .actions(&[
                ME.casts(Card::EndOfTheHunt),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                Player(P2).controls(Prop::Shielded, 1),
            ]),
        Scenario::new("a stolen creature is exiled to its owner's exile")
            .interaction(&[Card::ControlMagic])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::ControlMagic])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, SPELL)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::FlashCreature])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .actions(&[
                THEM.casts(Card::ControlMagic),
                Resolve,
                THEM.controls(Prop::FlashCreature, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::EndOfTheHunt),
                Resolve,
                ME.has(Zone::Exile, Prop::FlashCreature, 1),
                THEM.has(Zone::Graveyard, Card::ControlMagic, 1),
            ]),
    ];
}
