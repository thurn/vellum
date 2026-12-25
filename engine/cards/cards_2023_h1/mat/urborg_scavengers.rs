// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Scavengers {2}{B}
//! Creature — Spirit, 2/2
//!
//! Whenever this creature enters or attacks, exile target card from a graveyard. Put a +1/+1
//! counter on this creature.
//! This creature has flying as long as a card exiled with it has flying. The same is true for first
//! strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach,
//! trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_AND_GROW: Effect = sequence(&[
    exile_linked(target()),
    add_counters(this(), CounterKind::PlusOne, 1),
]);

const BORROWED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::UrborgScavengers
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&EXILE_AND_GROW),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&EXILE_AND_GROW)
            .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            modifications: &[Modification::BorrowKeywords {
                keywords: BORROWED,
                from: &LentFrom::ExiledWithThis(Filter::Any),
            }],
            condition: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Urborg Scavengers exiles a flier from a graveyard and borrows flying")
                .battlefield(P0, &[Card::Swamp; 3])
                .hand(P0, &[Card::UrborgScavengers])
                .graveyard(P0, &[Prop::Flier])
                .actions(&[
                    ME.casts(Card::UrborgScavengers),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Exile, Prop::Flier, 1),
                    ME.counters(Card::UrborgScavengers, CounterKind::PlusOne, 1),
                    ME.pt(Card::UrborgScavengers, 3, 3),
                ]),
        ];
}
