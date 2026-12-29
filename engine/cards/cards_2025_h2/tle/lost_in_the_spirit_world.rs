// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost in the Spirit World {2}{U}
//! Sorcery
//!
//! Return up to one target creature to its owner's hand. Create a 1/1 colorless Spirit creature
//! token with "This token can't block or be blocked by non-Spirit creatures."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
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

pub static CARD: CardDef = Printed::LostInTheSpiritWorld
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            create_tokens(you(), &SPIRIT, 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
