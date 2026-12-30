// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer Class {1}{U}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! The first artifact spell you cast each turn costs {1} less to cast.
//! {1}{U}: Level 2
//! When this Class becomes level 2, reveal cards from the top of your library until you reveal an
//! artifact card. Put that card into your hand and the rest on the bottom of your library in a
//! random order.
//! {5}{U}: Level 3
//! At the beginning of your end step, create a token that's a copy of target artifact you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static REVEALED: Revealed = Revealed {
    found: PutTo::Hand { reveal: false },
    rest: LibraryRest::Bottom(LibraryOrder::Random),
    matches: 1,
};

pub static CARD: CardDef = Printed::ArtificerClass
    .abilities(&[
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            Filter::Types(Types::ARTIFACT),
            SpellCost::Less(1),
        )),
        Ability::level(2, Cost::mana(mana("{1}{U}"))),
        Ability::becomes_class_level::<2>().effect(&reveal_until_then(
            you(),
            Filter::Types(Types::ARTIFACT),
            &REVEALED,
        )),
        Ability::level(3, Cost::mana(mana("{5}{U}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .at_class_level(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .card();
