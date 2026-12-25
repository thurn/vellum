// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Interrupter {1}{W}{W}
//! Creature — Bird Rogue, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, exile target spell. It becomes plotted. (Its owner may cast it as a
//! sorcery on a later turn without paying its mana cost.)
//! Spells your opponents cast from graveyards or from exile cost {2} more to cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Cast from any player's graveyard, or from exile.
const FROM_GRAVEYARDS_OR_EXILE: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::InZone(Zone::Graveyard),
        Filter::Owned(&Players::EachPlayer),
    ]),
    Filter::InZone(Zone::Exile),
]);

pub static CARD: CardDef = Printed::AvenInterrupter
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                exile(target()),
                permit_cast(
                    Players::OwnerOf(those()),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLOTTED,
                ),
            ])),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            FROM_GRAVEYARDS_OR_EXILE,
            SpellCost::More(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INTERRUPTER: &str = Card::AvenInterrupter;

    pub const SCENARIOS: &[Scenario] = &[
        // The plotted card costs nothing but the tax, on a later turn of its owner's. The lands
        // in hand keep each main phase open.
        Scenario::new(
            "A spell Aven Interrupter exiled is cast by its owner for {2} on a later turn",
        )
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::Plains; 3])
        .hand(P0, &[INTERRUPTER, Card::Plains])
        .library(P0, &[Card::Plains; 5])
        .battlefield(P1, &[Card::Island; 3])
        .hand(P1, &[Prop::Vanilla, Card::Island])
        .library(P1, &[Card::Island; 5])
        .actions(&[
            THEM.casts(Prop::Vanilla),
            ME.casts(INTERRUPTER),
            Resolve,
            THEM.has(Zone::Exile, Prop::Vanilla, 1),
            Action::assert(Assertion::CastAvailable {
                player: P1,
                zone: Zone::Exile,
                card: Prop::Vanilla,
                available: false,
            }),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.casts(Prop::Vanilla),
            THEM.tapped(Card::Island, 2),
            Resolve,
            THEM.controls(Prop::Vanilla, 1),
        ]),
    ];
}
