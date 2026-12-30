// Generated from the card store by `just card header`: notes go below the end marker.
//! Vronos, Masked Inquisitor {3}{U}{U}
//! Legendary Planeswalker — Vronos, loyalty 5
//!
//! +1: Up to two other target planeswalkers you control phase out at the beginning of the next end
//! step. (Treat them and anything attached to them as though they don't exist until your next
//! turn.)
//! −2: For each opponent, return up to one target nonland permanent that player controls to its
//! owner's hand.
//! −7: Target artifact you control becomes a 9/9 Construct artifact creature and gains vigilance,
//! indestructible, and "This creature can't be blocked."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VronosMaskedInquisitor
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&delay_with(3, target())),
        Ability::activated(Cost::loyalty(-2))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .for_each_opponent(),
            )
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(9)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Construct),
                    Modification::grant(0),
                    Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::INDESTRUCTIBLE)),
                ],
                Duration::Indefinite,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&phase_out(Objects::Carried)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
