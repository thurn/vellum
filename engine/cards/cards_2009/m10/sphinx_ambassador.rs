// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx Ambassador {5}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! Whenever this creature deals combat damage to a player, search that player's library for a card,
//! then that player chooses a card name. If you searched for a creature card that doesn't have that
//! name, you may put it onto the battlefield under your control. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxAmbassador
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::SearchZones {
                searcher: you(),
                owner: &Players::ThatPlayer,
                zones: &[Zone::Library],
                filter: Filter::Any,
                count: Amount::Fixed(1),
                found: Found::KeepWithoutShuffle,
                either: false,
            },
            // The card found stays "it" through the choice of a name.
            for_each_object(
                those(),
                &sequence(&[
                    choose_value(that_player(), ChosenKind::CardName),
                    if_then(
                        Condition::All(&[
                            Condition::Is(Objects::Each, Filter::Types(Types::CREATURE)),
                            Condition::Not(&Condition::HasChosenName(Objects::Each)),
                        ]),
                        &may(
                            you(),
                            &put_onto_battlefield(&onto_battlefield_under(Objects::Each, you())),
                        ),
                    ),
                ]),
            ),
            shuffle(that_player()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The name is chosen after the card is found, without seeing it.
        Scenario::new("Sphinx Ambassador takes the creature that wasn't named")
            .battlefield(P0, &[Card::SphinxAmbassador])
            .library(P1, &[Card::Watchwolf, Card::Counterspell])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::SphinxAmbassador),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(15),
                Resolve,
                ME.picks(Card::Watchwolf),
                THEM.names(Card::Counterspell),
                ME.yes(),
                ME.controls(Card::Watchwolf, 1),
            ]),
        Scenario::new("Sphinx Ambassador leaves the creature that was named")
            .battlefield(P0, &[Card::SphinxAmbassador])
            .library(P1, &[Card::Watchwolf, Card::Counterspell])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::SphinxAmbassador),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(15),
                Resolve,
                ME.picks(Card::Watchwolf),
                THEM.names(Card::Watchwolf),
                ME.controls(Card::Watchwolf, 0),
                THEM.has(Zone::Graveyard, Card::Watchwolf, 0),
            ]),
    ];
}
