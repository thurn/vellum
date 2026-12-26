// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrenn and Seven {3}{G}{G}
//! Legendary Planeswalker — Wrenn, loyalty 5
//!
//! +1: Reveal the top four cards of your library. Put all land cards revealed this way into your
//! hand and the rest into your graveyard.
//! 0: Put any number of land cards from your hand onto the battlefield tapped.
//! −3: Create a green Treefolk creature token with reach and "This token's power and toughness are
//! each equal to the number of lands you control."
//! −8: Return all permanent cards from your graveyard to your hand. You get an emblem with "You
//! have no maximum hand size."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wrenn and Seven
use vellum_card::PutOnto;
static TREEFOLK: CardDef = Token::TreefolkToken
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
pub static EMBLEM: CardDef = card(
    "Wrenn and Seven Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        when: When::AsUsual,
    })])],
);

pub static CARD: CardDef = Printed::WrennAndSeven
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(those())
            }),
        ])),
        Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &TREEFOLK, 1)),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            return_to_hand(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Types(Types::PERMANENT),
            )),
            get_emblem(you(), &EMBLEM),
        ])),
    ])
    .wordings(&[Wording::of(3).says_you_at(&[1]).joined(&[Join::Stop])])
    .card()
    .creating(&[&TREEFOLK, &EMBLEM]);
