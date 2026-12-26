// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathgorge Scavenger {2}{G}
//! Creature — Dinosaur, 3/2
//!
//! Whenever this creature enters or attacks, you may exile target card from a graveyard. If a
//! creature card is exiled this way, you gain 2 life. If a noncreature card is exiled this way,
//! this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Both branches read the exile result. A separate second instruction would read
// the outcome of the first condition instead. Neither test passes if no card moved.
const CREATURE_EXILED: Condition = Condition::Compare(
    Amount::Count(&Objects::Matching(
        &Objects::Those,
        Filter::Types(Types::CREATURE),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
const NONCREATURE_EXILED: Condition = Condition::Compare(
    Amount::Count(&Objects::Matching(
        &Objects::Those,
        Filter::Not(&Filter::Types(Types::CREATURE)),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[
        exile(target()),
        if_else(
            CREATURE_EXILED,
            &gain_life(you(), 2),
            &if_then(
                NONCREATURE_EXILED,
                &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            ),
        ),
    ]),
);

pub static CARD: CardDef = Printed::DeathgorgeScavenger
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCAVENGER: &str = Card::DeathgorgeScavenger;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Deathgorge Scavenger grows when the card it exiles is not a creature card")
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[SCAVENGER])
            .graveyard(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(SCAVENGER),
                Resolve,
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.life(20),
                ME.pt(SCAVENGER, 4, 3),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(SCAVENGER, 3, 2),
            ]),
        Scenario::new("Exiling an artifact creature gains life without increasing power")
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[SCAVENGER])
            .graveyard(P1, &[Card::Ornithopter])
            .actions(&[
                ME.casts(SCAVENGER),
                Resolve,
                Resolve,
                ME.yes(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.life(22),
                ME.pt(SCAVENGER, 3, 2),
            ]),
    ];
}
