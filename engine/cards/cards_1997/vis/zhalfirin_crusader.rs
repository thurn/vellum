// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhalfirin Crusader {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! {1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to any target
//! instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static TO_THIS: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::This)),
    combat: None,
};

pub static CARD: CardDef = Printed::ZhalfirinCrusader
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::flanking(),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::any_target())
            .effect(&Effect::ReplaceDamage {
                matching: &TO_THIS,
                rewrite: Rewrite::RedirectNext {
                    amount: RedirectedAmount::Fixed(1),
                    to: Recipients::target(SpecIx::new(0)),
                    choose_source: false,
                },
                duration: Duration::EndOfTurn,
            }),
    ])
    .card();
