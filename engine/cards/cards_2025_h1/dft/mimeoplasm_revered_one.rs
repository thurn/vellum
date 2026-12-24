// Generated from the card store by `just card header`: notes go below the end marker.
//! Mimeoplasm, Revered One {X}{B}{G}{U}
//! Legendary Creature — Ooze, 0/0
//!
//! As Mimeoplasm enters, exile up to X creature cards from your graveyard. It enters with three
//! +1/+1 counters on it for each creature card exiled this way.
//! {2}: Mimeoplasm becomes a copy of target creature card exiled with it, except it's 0/0 and has
//! this ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MimeoplasmReveredOne
    .abilities(&[
        Ability::replacing(&Replacement::exile_up_to_x_as_enters(3, &creature())),
        BECOME_COPY,
    ])
    .grants(&[BECOME_COPY])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(0, 0),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

const BECOME_COPY: Ability = Ability::activated(Cost::mana(mana("{2}")))
    .target(&TargetSpec::exiled_with_this(creature()))
    .effect(&become_copy_except(this(), target(), ExceptIx::new(0)));
