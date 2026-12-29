// Generated from the card store by `just card header`: notes go below the end marker.
//! Baboon Spirit {2}{U}
//! Creature — Monkey Spirit, 2/4
//!
//! Whenever another nontoken Spirit you control enters, create a 1/1 colorless Spirit creature
//! token with "This token can't block or be blocked by non-Spirit creatures."
//! {3}{U}: Exile another target creature you control. Return it to the battlefield under its
//! owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SPIRIT: CardDef = unprinted_token(
    "Spirit Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Spirit]),
    Colors::NONE,
    Some((1, 1)),
)
.abilities(&[
    Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Subtype(Subtype::Spirit),
        },
        when: When::AsUsual,
    }),
    Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Subtype(Subtype::Spirit)),
    ))
    .in_paragraph_before(),
])
.card();

pub static CARD: CardDef = Printed::BaboonSpirit
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
