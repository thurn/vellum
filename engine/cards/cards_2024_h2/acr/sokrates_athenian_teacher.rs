// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokrates, Athenian Teacher {1}{W}{U}
//! Legendary Creature — Human Advisor, 0/4
//!
//! Defender
//! Sokrates has hexproof as long as it's untapped.
//! Sokratic Dialogue — {T}: Until end of turn, target creature gains "If this creature would deal
//! combat damage to a player, prevent that damage. This creature's controller and that player each
//! draw half that many cards, rounded down."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ITS_COMBAT_DAMAGE_TO_A_PLAYER: DamageMatch = DamageMatch {
    source: Filter::OneOf(&Objects::This),
    to: Some(Recipients::Players(Players::EachPlayer)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::SokratesAthenianTeacher
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::This,
                Filter::Tapped,
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Sokratic Dialogue")])
    .grants(&[Ability::replacing(
        &Replacement::prevents_damage_and_both_draw_half(&ITS_COMBAT_DAMAGE_TO_A_PLAYER),
    )])
    .card();
