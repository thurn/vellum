// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya, Orzhov Usurper {1}{W}{B}
//! Legendary Planeswalker — Kaya, loyalty 3
//!
//! +1: Exile up to two target cards from a single graveyard. You gain 2 life if at least one
//! creature card was exiled this way.
//! −1: Exile target nonland permanent with mana value 1 or less.
//! −5: Kaya deals damage to target player equal to the number of cards that player owns in exile
//! and you gain that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At least one creature card was exiled this way."
static EXILED_CREATURES: Objects = Objects::Matching(&Objects::Those, creature());

/// The cards the player this is read for owns in exile.
static OWNED_IN_EXILE: Amount = Amount::Count(&Objects::All {
    zone: Zone::Exile,
    filter: Filter::Owned(&Players::You),
});

/// "The number of cards that player owns in exile": [`Amount::Most`] reads the count with the
/// targeted player as "you".
const THEIRS_IN_EXILE: Amount = Amount::Most(target_player(), &OWNED_IN_EXILE);

pub static CARD: CardDef = Printed::KayaOrzhovUsurper
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&sequence(&[
                exile(target()),
                if_then(exists(&EXILED_CREATURES), &gain_life(you(), 2)),
            ])),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    mana_value_at_most(1),
                ]),
            ))
            .effect(&exile(target())),
        Ability::activated(Cost::loyalty(-5))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: THEIRS_IN_EXILE,
                },
                Effect::GainLife {
                    player: you(),
                    amount: THEIRS_IN_EXILE,
                },
            ])),
    ])
    .card();
