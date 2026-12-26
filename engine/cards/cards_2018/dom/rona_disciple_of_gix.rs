// Generated from the card store by `just card header`: notes go below the end marker.
//! Rona, Disciple of Gix {1}{U}{B}
//! Legendary Creature — Human Artificer, 2/2
//!
//! When Rona enters, you may exile target historic card from your graveyard. (Artifacts,
//! legendaries, and Sagas are historic.)
//! You may cast spells from among cards exiled with Rona.
//! {4}, {T}: Exile the top card of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may cast spells from among cards exiled with Rona."
static CAST_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands: false,
        pay_life: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::RonaDiscipleOfGix
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Historic]),
            ))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::rule_change(&CAST_EXILED),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .effect(&exile_linked(top_of_library(&you(), 1))),
    ])
    .card();
