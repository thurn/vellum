// Generated from the card store by `just card header`: notes go below the end marker.
//! The Pandorica {2}{W}
//! Legendary Artifact
//!
//! You may choose not to untap The Pandorica during your untap step.
//! {1}{W}, {T}: Untap another target nonland permanent, then it phases out. It can't phase in for
//! as long as The Pandorica remains tapped. When The Pandorica becomes untapped or leaves the
//! battlefield, that permanent phases in. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It can't phase in for as long as The Pandorica remains tapped."
const HELD: Effect = Effect::ChangeRule {
    rule: &RuleChange {
        players: Players::You,
        what: Governed::CantPhaseIn(target()),
        when: When::Never,
    },
    duration: Duration::WhileSource(SourceBound::TAPPED),
};

pub static CARD: CardDef = Printed::ThePandorica
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::Not(&land())).other())
            .effect(&sequence(&[
                Effect::Untap(target()),
                phase_out(target()),
                HELD,
                delay_with(2, target()),
            ])),
        Ability::triggered(
            &Trigger::BECOMES_UNTAPPED
                .also(&Trigger::LEAVES.next())
                .next(),
        )
        .effect(&Effect::Keyword(&KeywordEffect::PhaseIn(carried_object()))),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
