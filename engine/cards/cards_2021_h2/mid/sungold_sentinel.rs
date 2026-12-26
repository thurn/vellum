// Generated from the card store by `just card header`: notes go below the end marker.
//! Sungold Sentinel {1}{W}
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature enters or attacks, exile up to one target card from a graveyard.
//! Coven — {1}{W}: Choose a color. This creature gains hexproof from that color until end of turn
//! and can't be blocked by creatures of that color this turn. Activate only if you control three or
//! more creatures with different powers.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PAIRED_EFFECT_0: Effect = exile(target());

pub static CARD: CardDef = Printed::SungoldSentinel
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[
                choose_value(you(), ChosenKind::Color),
                modify(
                    this(),
                    &[Modification::HexproofFromChosenColor],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &const {
                        blocked_by(
                            this(),
                            BlockedBy::Matching(&Filter::Chosen(ChosenKind::Color)),
                        )
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(2, "Coven")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
