// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Cursed Huntsman {4}{B}{G}
//! Legendary Planeswalker — Garruk, loyalty 5
//!
//! 0: Create two 2/2 black and green Wolf creature tokens with "When this token dies, put a loyalty
//! counter on each Garruk you control."
//! −3: Destroy target creature. Draw a card.
//! −6: You get an emblem with "Creatures you control get +3/+3 and have trample."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Garruk, Cursed Huntsman
static WOLF: CardDef = Token::WolfTokenBg
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Subtype(Subtype::Garruk),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::Loyalty,
        1,
    ))])
    .card();
const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static EMBLEM: CardDef = card(
    "Garruk, Cursed Huntsman Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])],
);

pub static CARD: CardDef = Printed::GarrukCursedHuntsman
    .abilities(&[
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &WOLF, 2)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[destroy(target()), draw(you(), 1)])),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card()
    .creating(&[&WOLF, &EMBLEM]);
