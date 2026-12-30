// Generated from the card store by `just card header`: notes go below the end marker.
//! Interdict {1}{U}
//! Instant
//!
//! Counter target activated ability from an artifact, creature, enchantment, or land. That
//! permanent's activated abilities can't be activated this turn. (Mana abilities can't be
//! targeted.)
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Interdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::ActivatedAbility,
            Filter::Types(
                Types::ARTIFACT
                    .union(Types::CREATURE)
                    .union(Types::ENCHANTMENT)
                    .union(Types::LAND),
            ),
        ))
        .effect(&sequence(&[
            counter(target()),
            change_rule(
                &RuleChange {
                    players: Players::EachPlayer,
                    what: Governed::ActivateAbilitiesOf(Objects::SourcesToCounter),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
