// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullhide Ferox {2}{G}{G}
//! Creature — Beast, 6/6
//!
//! Hexproof
//! You can't cast noncreature spells.
//! {2}: This creature loses all abilities until end of turn. Any player may activate this ability.
//! If a spell or ability an opponent controls causes you to discard this card, put it onto the
//! battlefield instead of putting it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NullhideFerox
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Not(&Filter::Types(Types::CREATURE))),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{2}")))
            .effect(&modify(
                this(),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            ))
            .any_player(),
        Ability::discarded_onto_battlefield(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FEROX: &str = Card::NullhideFerox;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent takes Nullhide Ferox's hexproof away and then targets it")
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[FEROX])
            .battlefield(P1, &[Card::Forest, Card::Forest, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                // Neither player can respond, so it resolves at once.
                THEM.activates(FEROX, 1),
                THEM.casts(Card::Unsummon),
                ME.has(Zone::Hand, FEROX, 1),
            ]),
        // The ruling: the ability is gone with the others until the turn is over.
        Scenario::new("its controller may cast noncreature spells once it has no abilities")
            .interaction(&[Card::GiantGrowth])
            .battlefield(P0, &[FEROX, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[Card::GiantGrowth])
            .actions(&[
                ME.activates(FEROX, 1),
                Resolve,
                ME.can_activate(FEROX, false),
                ME.casts(Card::GiantGrowth),
                Resolve,
                ME.pt(FEROX, 9, 9),
            ]),
    ];
}
