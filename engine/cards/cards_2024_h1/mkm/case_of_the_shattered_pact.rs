// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Shattered Pact {2}
//! Enchantment — Case
//!
//! When this Case enters, search your library for a basic land card, reveal it, put it into your
//! hand, then shuffle.
//! To solve — There are five colors among permanents you control. (If unsolved, solve at the
//! beginning of your end step.)
//! Solved — At the beginning of combat on your turn, target creature you control gains flying,
//! double strike, and vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_PERMANENTS: Objects = permanents(yours());

const FIVE_COLORS: Condition = Condition::Compare(
    Amount::Distinct(Quality::Color, &YOUR_PERMANENTS),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

const YOUR_CREATURE: TargetSpec = TargetSpec::permanent(creature_you_control());

pub static CARD: CardDef = Printed::CaseOfTheShatteredPact
    .abilities(&[
        when_enters(&search(you(), BASIC_LAND, Found::RevealToHand)),
        Ability::to_solve(&FIVE_COLORS),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&YOUR_CREATURE)
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::DOUBLE_STRIKE)
                        .union(Keywords::VIGILANCE),
                )],
                Duration::EndOfTurn,
            ))
            .solved(),
    ])
    .card();
