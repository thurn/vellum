// Generated from the card store by `just card header`: notes go below the end marker.
//! Inventive Iteration {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Return up to one target creature or planeswalker to its owner's hand.
//! II — Return an artifact card from your graveyard to your hand. If you can't, draw a card.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Living Breakthrough
//! Enchantment Creature — Moonfolk, 3/3
//!
//! Flying
//! Whenever you cast a spell, your opponents can't cast spells with the same mana value as that
//! spell until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::filter::stat::mana_value_of_that_spell;

pub static CARD: CardDef = card_with_shape(
    Card::InventiveIteration,
    PrintedShape::InventiveIteration,
    &[
        Printed::InventiveIteration.abilities(&[
            Ability::chapter(1)
                .target(
                    &TargetSpec::permanent(Filter::Types(
                        Types::CREATURE.union(Types::PLANESWALKER),
                    ))
                    .optional(),
                )
                .effect(&return_to_hand(target())),
            Ability::chapter(2).effect(&sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::ARTIFACT)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
                if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
            ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::LivingBreakthrough
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(
                    &change_rule(
                        &RuleChange {
                            players: Players::EachOpponent,
                            what: Governed::CastSpells(mana_value_of_that_spell()),
                            when: When::Never,
                        },
                        Duration::UntilYourNextTurn,
                    ),
                ),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BREAKTHROUGH: &str = Card::InventiveIteration;
    const SHOCK: &str = Card::Shock;
    const STRIKE: &str = Card::LightningStrike;
    const BLAZE: &str = Card::Blaze;
    const DIVINATION: &str = Card::Divination;

    pub const SCENARIOS: &[Scenario] = &[
        // The trigger does nothing until it resolves, so until then a spell of the same mana
        // value may answer the one that caused it.
        Scenario::new("an opponent can't cast a spell with that mana value once it resolves")
            .interaction(&[SHOCK, STRIKE])
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(BREAKTHROUGH).transformed().tapped()])
            .battlefield(P0, &[Card::Mountain; 2])
            .hand(P0, &[SHOCK, SHOCK])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P1, &[SHOCK, STRIKE])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                ME.passes(),
                // Passing, Shock and Lightning Strike.
                THEM.deciding(DecisionKind::Priority, 3),
                THEM.passes(),
                ME.passes(),
                // Passing and Lightning Strike.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
        // {X}{R} has mana value 3 only at X = 2: a smaller and a larger X are both allowed.
        Scenario::new("an X spell may take any X but the one that gives that mana value")
            .interaction(&[DIVINATION, BLAZE])
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(BREAKTHROUGH).transformed().tapped()])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[DIVINATION])
            .library(P0, &[Card::Island; 4])
            .battlefield(P1, &[Card::Mountain; 4])
            .hand(P1, &[BLAZE])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(DIVINATION),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BLAZE),
                // X = 0, 1 or 3.
                THEM.deciding(DecisionKind::X, 3),
                THEM.x(3),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
        Scenario::new("the mana value is free to cast again from your next turn")
            .interaction(&[SHOCK, STRIKE])
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(BREAKTHROUGH).transformed().tapped()])
            .battlefield(P0, &[Card::Mountain; 2])
            .hand(P0, &[SHOCK, SHOCK])
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P1, &[SHOCK, STRIKE])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                // Passing, Lightning Strike and the Island just drawn.
                THEM.deciding(DecisionKind::Priority, 3),
                advance_to(3, TurnStep::PrecombatMain),
                ME.passes(),
                THEM.casts(SHOCK),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
            ]),
        // Mana values 1 and 3 are both stopped, which leaves Blaze X = 1 and X = 3.
        Scenario::new("each spell you cast stops its own mana value")
            .interaction(&[SHOCK, DIVINATION, BLAZE])
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(BREAKTHROUGH).transformed().tapped()])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[SHOCK, DIVINATION])
            .library(P0, &[Card::Island; 4])
            .battlefield(P1, &[Card::Mountain; 4])
            .hand(P1, &[BLAZE])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.casts(DIVINATION),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BLAZE),
                THEM.deciding(DecisionKind::X, 2),
                THEM.x(1),
                THEM.targets_player(ME),
                Resolve,
                ME.life(19),
            ]),
    ];
}
