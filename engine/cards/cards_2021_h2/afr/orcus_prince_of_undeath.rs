// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcus, Prince of Undeath {X}{2}{B}{R}
//! Legendary Creature — Demon, 5/3
//!
//! Flying, trample
//! When Orcus enters, choose one —
//! • Each other creature gets -X/-X until end of turn. You lose X life.
//! • Return up to X target creature cards with total mana value X or less from your graveyard to
//! the battlefield. They gain haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED: TargetSpec = TargetSpec::up_to_x(
    TargetKind::GraveyardCard,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
)
.total_at_most(Stat::ManaValue, &Amount::X);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            modify(
                Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
                &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
                Duration::EndOfTurn,
            ),
            Effect::LoseLife {
                player: Players::You,
                amount: Amount::X,
            },
        ]),
        &[],
    ),
    Mode::new(
        &sequence(&[
            put_onto_battlefield(&onto_battlefield_under(target(), you())),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]),
        &[RETURNED],
    ),
]);

pub static CARD: CardDef = Printed::OrcusPrinceOfUndeath
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
