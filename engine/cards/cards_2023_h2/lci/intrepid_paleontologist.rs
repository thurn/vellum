// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Paleontologist {1}{G}
//! Creature — Human Druid, 2/2
//!
//! {T}: Add one mana of any color.
//! {2}: Exile target card from a graveyard.
//! You may cast Dinosaur creature spells from among cards you own exiled with this creature. If you
//! cast a spell this way, that creature enters with a finality counter on it. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_DINOSAURS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastOwnedExiledWithThis {
        spells: Filter::All(&[creature(), Filter::Subtype(Subtype::Dinosaur)]),
        enters_with: Some((CounterKind::Finality, 1)),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::IntrepidPaleontologist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&exile_linked(target())),
        Ability::rule_change(&CAST_DINOSAURS),
    ])
    .card();
