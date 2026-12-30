// Generated from the card store by `just card header`: notes go below the end marker.
//! Grell Philosopher {2}{U}
//! Creature — Horror Wizard, 1/4
//!
//! Aberrant Tinkering — When this creature enters and at the beginning of your upkeep, each Horror
//! you control gains all activated abilities of target artifact an opponent controls until end of
//! turn. You may spend blue mana as though it were mana of any color to activate those abilities.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each Horror you control gains all activated abilities of target artifact an opponent controls
/// until end of turn. You may spend blue mana as though it were mana of any color to activate those
/// abilities."
static TINKER: Effect = modify(
    permanents(Filter::All(&[Filter::Subtype(Subtype::Horror), yours()])),
    &[Modification::Lend(&Lent {
        from: LentFrom::TARGET,
        which: Lends::ActivatedColorAsAny(ManaColor::Blue),
    })],
    Duration::EndOfTurn,
);
const THEIR_ARTIFACT: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::GrellPhilosopher
    .abilities(&[
        when_enters(&TINKER).target(&THEIR_ARTIFACT),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&THEIR_ARTIFACT)
            .effect(&TINKER)
            .in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Aberrant Tinkering")])
    .wordings(&[Wording::of(0).says_each()])
    .card();
