// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri, the Lithomancer {3}{W}{W}
//! Legendary Planeswalker — Nahiri, loyalty 3
//!
//! +2: Create a 1/1 white Kor Soldier creature token. You may attach an Equipment you control to
//! it.
//! −2: You may put an Equipment card from your hand or graveyard onto the battlefield.
//! −10: Create a colorless Equipment artifact token named Stoneforged Blade. It has indestructible,
//! "Equipped creature gets +5/+5 and has double strike," and equip {0}.
//! Nahiri, the Lithomancer can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nahiri, the Lithomancer
static KOR_SOLDIER: CardDef = Token::KorSoldierToken.card();
static STONEFORGED_BLADE: CardDef = unprinted_token(
    "Stoneforged Blade",
    Supertypes::NONE,
    Types::ARTIFACT,
    Subtypes::of(&[Subtype::Equipment]),
    Colors::NONE,
    None,
)
.keywords(Keywords::INDESTRUCTIBLE)
.abilities(&[
    Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(5, 5),
            Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
        ],
    }),
    Ability::equip(ManaCost::generic(0)),
])
.card();
const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

pub static CARD: CardDef = Printed::NahiriTheLithomancer
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            create_tokens(you(), &KOR_SOLDIER, 1),
            for_each_object(
                those(),
                &sequence(&[
                    may_choose(
                        you(),
                        permanents(Filter::All(&[EQUIPMENT, Filter::Whose(&Players::You)])),
                        Prompt::new(Purpose::AttachWhich).most(1),
                    ),
                    attach(those(), Objects::Each),
                ]),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            may_choose(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, EQUIPMENT),
                    &cards_in(Zone::Graveyard, &Players::You, EQUIPMENT),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
        ])),
        Ability::activated(Cost::loyalty(-10)).effect(&create_tokens(you(), &STONEFORGED_BLADE, 1)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&KOR_SOLDIER, &STONEFORGED_BLADE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
