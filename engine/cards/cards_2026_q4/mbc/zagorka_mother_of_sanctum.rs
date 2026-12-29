// Generated from the card store by `just card header`: notes go below the end marker.
//! Zagorka, Mother of Sanctum {1}{G}{U}{R}
//! Legendary Creature — Human Peasant, 4/2
//!
//! Vigilance, trample
//! At the beginning of your end step, each player may create a tapped land token named Sanctum with
//! "{T}: Add one mana of any color." Each opponent who does can't attack you during their next
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SANCTUM: CardDef = unprinted_token(
    "Sanctum",
    Supertypes::NONE,
    Types::LAND,
    Subtypes::NONE,
    Colors::NONE,
    None,
)
.abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
.card();

static CANT_ATTACK_YOU_NEXT_TURN: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttackYou(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Any,
    }),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ZagorkaMotherOfSanctum
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&for_each_player(
            Players::EachPlayer,
            &sequence(&[
                may(
                    that_player(),
                    &create_tapped_tokens(that_player(), &SANCTUM, 1),
                ),
                if_then(
                    if_you_do(),
                    &change_rule(&CANT_ATTACK_YOU_NEXT_TURN, Duration::DuringTheirNextTurn),
                ),
            ]),
        )),
    ])
    .card()
    .creating(&[&SANCTUM]);
