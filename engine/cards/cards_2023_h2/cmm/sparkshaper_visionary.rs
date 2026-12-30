// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkshaper Visionary {2}{U}
//! Creature — Human Wizard, 0/5
//!
//! At the beginning of combat on your turn, choose any number of target planeswalkers you control.
//! Until end of turn, they become 3/3 blue Bird creatures with flying, hexproof, and "Whenever this
//! creature deals combat damage to a player, scry 1." (They're no longer planeswalkers. Loyalty
//! abilities can still be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkshaperVisionary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .range(0, u8::MAX),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::SetColors(Colors::BLUE),
                    Modification::AddKeywords(Keywords::FLYING.union(Keywords::HEXPROOF)),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Bird),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&scry(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
