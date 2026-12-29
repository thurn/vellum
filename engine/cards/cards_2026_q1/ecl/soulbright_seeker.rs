// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulbright Seeker {R}
//! Creature — Elemental Sorcerer, 2/1
//!
//! As an additional cost to cast this spell, behold an Elemental or pay {2}. (To behold an
//! Elemental, choose an Elemental you control or reveal an Elemental card from your hand.)
//! {R}: Target creature you control gains trample until end of turn. If this is the third time this
//! ability has resolved this turn, add {R}{R}{R}{R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulbrightSeeker
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Elemental))]),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(4)),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEEKER: &str = Card::SoulbrightSeeker;
    const STIFLE: &str = Card::Stifle;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("countered activation does not count toward third resolution")
            .interaction(&[STIFLE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    SEEKER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[STIFLE])
            .actions(&[
                ME.activates(SEEKER, 0),
                Resolve,
                ME.activates(SEEKER, 0),
                ME.passes(),
                THEM.casts(STIFLE),
                Resolve,
                ME.activates(SEEKER, 0),
                Resolve,
                ME.mana(ManaColor::Red, 0),
                ME.activates(SEEKER, 0),
                Resolve,
                ME.mana(ManaColor::Red, 4),
            ]),
        Scenario::new("cast by paying two generic instead of beholding")
            .hand(P0, &[SEEKER])
            .battlefield(P0, &[Card::Mountain; 3])
            .actions(&[ME.casts(SEEKER), Resolve, ME.controls(SEEKER, 1)]),
    ];
}
