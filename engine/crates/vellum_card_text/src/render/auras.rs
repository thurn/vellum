//! Templates for what is said only of Auras: an enchant ability, the card an Aura enchants in a
//! graveyard, a card that returns as an Aura, and Aura cards that return attached.

use super::effects::says_nothing;
use super::filters::Kind;
use super::{Attached, Ctx};
use crate::ability::{Ability, AbilityKind};
use crate::continuous::Modification;
use crate::effect::{Amount, Condition, Departure, Effect, Objects, PickLimit, Players, PutOnto};
use crate::filter::Filter;
use crate::{CardDef, FaceIx, Subtype, Types, Zone};

/// `text`, a whole paragraph, with "this Aura" for `this`, "this enchantment". Where the paragraph
/// makes it an Aura, the words before that stay.
pub(super) fn naming_the_aura(text: &str, this: &str) -> String {
    let from = text.find("becomes an Aura").unwrap_or(0);
    let (before, after) = text.split_at(from);
    format!("{before}{}", after.replace(this, "this Aura"))
}

impl Ctx {
    /// "Return it to the battlefield. It's an Aura enchantment with enchant creature you control
    /// and "...," and it loses all other abilities": a card that died and enters as an Aura
    /// ([`crate::enters_as_aura`]). Its controller chooses what it enchants, so it enters under
    /// that player's control, which the text leaves out. A card that keeps its own abilities says
    /// nothing of them, as Old-Growth Troll does.
    pub(super) fn returns_as_aura(&mut self, onto: &PutOnto) -> Option<String> {
        let PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: Some(Players::You),
            tapped: false,
            linked: false,
            attacking: None,
            counters: [],
            changed:
                changed @ [
                    Modification::SetTypes(Types::ENCHANTMENT),
                    Modification::SetSubtypeWord(_),
                    rest @ ..,
                ],
            ..
        } = *onto
        else {
            return None;
        };
        let (loses, granted) = match rest {
            [Modification::LoseAllAbilities, granted @ ..] => (true, granted),
            granted => (false, granted),
        };
        let [Modification::Grant(enchant), Modification::Grant(other)] = granted else {
            return None;
        };
        if !crate::enters_as_aura(changed) {
            return None;
        }
        let ability = self.face?.grants.get(enchant.index())?;
        let filter = ability.targets().first()?.filter;
        let enchant = super::words::uncapitalized(&self.enchant(ability)?);
        // The other ability is one of an Aura: "enchanted creature gains indestructible".
        let noun = super::enchanted_noun(filter);
        let attached = std::mem::replace(&mut self.attached, Attached::Aura { noun, card: false });
        let granted = self.granted(*other);
        self.attached = attached;
        let returned = "return it to the battlefield. It's an Aura enchantment with";
        // An ability that itself quotes one is quoted with single marks inside. The loss is then a
        // sentence of its own: "'{T}: Add three mana of any one color. You get two rad counters.'"
        // Harold and Bob loses all other abilities."
        let inside = granted.trim_matches('"').to_owned();
        if inside.contains('"') {
            let inside = inside.replace('"', "'");
            let closed = if granted.ends_with("\"\"") { "'" } else { "" };
            let said = format!("{returned} {enchant} and \"{inside}{closed}\"");
            return Some(if loses {
                format!("{said} {} loses all other abilities", self.this)
            } else {
                said
            });
        }
        Some(if loses {
            // A comma stands in place of the quoted sentence's period, inside the quotation.
            let granted = granted.replace(".\"", ",\"");
            format!("{returned} {enchant} and {granted} and it loses all other abilities")
        } else {
            format!("{returned} {enchant} and {granted}")
        })
    }

    /// "Create a green Aura enchantment token named Settlement attached to up to one target land you
    /// control. It has enchant land and "Enchanted land has ...": what an instruction calls an Aura
    /// token that it names, and the sentence after it that says what the token has. `None` for a
    /// token that is no Aura or has no enchant ability.
    pub(super) fn named_aura_token(token: &'static CardDef) -> Option<(String, String)> {
        let [face] = token.faces else {
            return None;
        };
        let subtypes = face.subtypes.read(&crate::Words::NONE);
        if !subtypes.contains(Subtype::Aura) || face.enchant_spec().is_none() {
            return None;
        }
        let colors = super::words::colors_in_pair_order(face.defined_colors());
        let color = if colors.is_empty() {
            "colorless".to_owned()
        } else {
            super::words::list(&colors, "and")
        };
        let one = format!("{color} Aura enchantment token named {}", token.name);
        let abilities: Vec<String> = (face.abilities.iter())
            .map(|ability| {
                let said = super::card::render_ability_of(token, FaceIx::FRONT, ability);
                if ability.kind() == AbilityKind::Spell {
                    super::words::uncapitalized(said.trim_end_matches('.'))
                } else {
                    format!("\"{}\"", said.replace('"', "'"))
                }
            })
            .collect();
        let has = super::words::list(&abilities, "and");
        Some((super::words::with_article(&one), format!("It has {has}")))
    }

    /// "Becomes an Aura with enchant creature": the subtype and the enchant ability that one effect
    /// gives a permanent, said together. "Loses this ability and becomes an Aura enchantment with
    /// enchant creature" where it also loses the ability that says so and its other card types.
    /// `None` for any other parts.
    pub(super) fn becomes_aura(
        &mut self,
        modifications: &[Modification],
        plural: bool,
    ) -> Option<String> {
        let (loses, enchant) = match modifications {
            [
                Modification::SetSubtypeWord(_),
                Modification::Grant(enchant),
            ] => (false, enchant),
            &[
                Modification::LoseAbility(lost),
                Modification::SetTypes(Types::ENCHANTMENT),
                Modification::SetSubtypeWord(_),
                Modification::Grant(ref enchant),
            ] if self.is_said_by(lost, modifications) => (true, enchant),
            _ => return None,
        };
        if !crate::enters_as_aura(modifications) {
            return None;
        }
        let ability = self.face?.grants.get(enchant.index())?;
        let enchant = super::words::uncapitalized(&self.enchant(ability)?);
        Some(match (loses, plural) {
            (false, false) => format!("becomes an Aura with {enchant}"),
            (false, true) => format!("become an Aura with {enchant}"),
            (true, false) => {
                format!("loses this ability and becomes an Aura enchantment with {enchant}")
            }
            (true, true) => {
                format!("lose this ability and become an Aura enchantment with {enchant}")
            }
        })
    }

    /// Whether the ability at `ix` of the face being rendered is one with an instruction that makes
    /// these `modifications`, so that they call it "this ability".
    fn is_said_by(&self, ix: crate::AbilityIx, modifications: &[Modification]) -> bool {
        let ability = self.face.and_then(|face| face.abilities.get(ix.index()));
        ability.is_some_and(|ability| {
            ability.data_effects().any(|effect| {
                effect.any(&|instruction| {
                    matches!(instruction, Effect::Modify { modifications: these, .. }
                        if *these == modifications)
                })
            })
        })
    }

    /// "Return any number of Aura cards from your graveyard to the battlefield attached to
    /// creatures you control. Exile those Auras at the beginning of your next end step. If those
    /// Auras would leave the battlefield, exile them instead of putting them anywhere else."
    pub(super) fn any_number_returned_attached(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        players: Players::You,
                        filter,
                    },
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            },
            Effect::PutOntoAttached { put, host },
            ref rest @ ..,
        ] = effects
        else {
            return None;
        };
        let &PutOnto {
            objects: Objects::Those,
            under: None,
            tapped: false,
            linked: false,
            counters: [],
            changed: [],
            ..
        } = put
        else {
            return None;
        };
        let (card, permanent) = (Kind::Card(None), Kind::Permanent);
        let cards = self.noun(filter, card).plural(card);
        let hosts = self.noun(*host, permanent).plural(permanent);
        let those = format!("those {}", self.noun(filter, permanent).plural(permanent));
        let mut clauses = vec![format!(
            "return any number of {cards} from your graveyard to the battlefield attached to {hosts}"
        )];
        for effect in rest {
            self.plural = true;
            let said = self.effect(effect);
            clauses.extend(said.into_iter().map(|clause| {
                match effect {
                    Effect::Delay {
                        object: Some(Objects::Those),
                        ..
                    } => clause.replacen("that card", &those, 1),
                    Effect::ExiledInstead {
                        objects: Objects::Those,
                        of: Departure::Leaving,
                    } => clause
                        .replacen("if they", &format!("if {those}"), 1)
                        .replacen("if them", &format!("if {those}"), 1),
                    _ => clause,
                }
            }));
        }
        Some(clauses)
    }

    /// "Return each Aura card from your graveyard to the battlefield. Only creatures can be
    /// enchanted this way."
    pub(super) fn returned_each_attached(
        &mut self,
        put: &PutOnto,
        host: &Filter,
    ) -> Option<String> {
        let &PutOnto {
            objects:
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::You,
                    filter,
                },
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            attacking_if: None,
            counters: [],
            changed: [],
            ..
        } = put
        else {
            return None;
        };
        let (card, permanent) = (Kind::Card(None), Kind::Permanent);
        let noun = self.noun(filter, card).singular(card);
        let hosts = self.noun(*host, permanent).plural(permanent);
        Some(format!(
            "return each {noun} from your graveyard to the battlefield. Only {hosts} can be enchanted this way"
        ))
    }

    /// "You may attach to it any number of Auras on the battlefield and you may put onto the
    /// battlefield attached to it any number of Aura cards that could enchant it from your graveyard
    /// and/or hand."
    pub(super) fn any_number_attached_and_put(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let any_number = |effect: &Effect| match *effect {
            Effect::ChooseCards {
                player: Players::You,
                among,
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            } => Some(among),
            _ => None,
        };
        let [
            permanents,
            Effect::Attach {
                objects: Objects::Those,
                to,
            },
            cards,
            Effect::PutOntoAttached {
                put:
                    PutOnto {
                        objects: Objects::Those,
                        under: None,
                        tapped: false,
                        linked: false,
                        counters: [],
                        changed: [],
                        ..
                    },
                host: Filter::OneOf(host),
            },
        ] = effects
        else {
            return None;
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter: moved,
        } = any_number(permanents)?
        else {
            return None;
        };
        let Objects::And(
            &Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            },
            &Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: in_hand,
            },
        ) = any_number(cards)?
        else {
            return None;
        };
        if *host != to || filter != in_hand {
            return None;
        }
        let (card, permanent) = (Kind::Card(None), Kind::Permanent);
        let moved = self.noun(moved, permanent).plural(permanent);
        let host = self.objects(*to);
        let cards = self.noun(filter, card).plural(card);
        Some(vec![format!(
            "you may attach to {host} any number of {moved} on the battlefield and you may put \
             onto the battlefield attached to {host} any number of {cards} from your graveyard \
             and/or hand"
        )])
    }

    /// "Return any number of Aura cards that were attached to it from your graveyard to the
    /// battlefield attached to target creature, then attach any number of Equipment that were
    /// attached to it to that creature". That a card offered could enchant the creature is left
    /// out, since no other card could be put onto the battlefield attached to it.
    pub(super) fn former_attachments_moved(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let any_number = |effect: &Effect| match *effect {
            Effect::ChooseCards {
                player: Players::You,
                among,
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            } => Some(among),
            _ => None,
        };
        let [
            cards,
            Effect::PutOntoAttached {
                put:
                    PutOnto {
                        objects: Objects::Those,
                        under: None,
                        tapped: false,
                        linked: false,
                        attacking: None,
                        attacking_if: None,
                        counters: [],
                        changed: [],
                        ..
                    },
                host: Filter::OneOf(host),
            },
            permanents,
            Effect::Attach {
                objects: Objects::Those,
                to,
            },
        ] = effects
        else {
            return None;
        };
        let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter:
                Filter::All(
                    &[
                        returned,
                        Filter::AttachedTo(Objects::TriggeredOn),
                        Filter::CouldEnchant(could),
                    ],
                ),
        } = any_number(cards)?
        else {
            return None;
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[moved, Filter::AttachedTo(Objects::TriggeredOn)]),
        } = any_number(permanents)?
        else {
            return None;
        };
        if *host != to || could != to || !matches!(to, Objects::Target(_)) {
            return None;
        }
        let (card, permanent) = (Kind::Card(None), Kind::Permanent);
        let returned = self.noun(returned, card).plural(card);
        let moved = self.noun(moved, permanent).plural(permanent);
        let host = self.objects(*to);
        Some(vec![format!(
            "return any number of {returned} that were attached to it from your graveyard to the \
             battlefield attached to {host}, then attach any number of {moved} that were attached \
             to it to that creature"
        )])
    }

    /// "Attach target Aura attached to a creature or land to another permanent of that type",
    /// which the card vocabulary writes as a branch on what the Aura's host is: a creature, a
    /// land, or both. Every branch offers the other permanents of the host's types that the Aura
    /// can enchant.
    pub(super) fn aura_moved_to_another(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&'static Effect>,
    ) -> Option<Vec<String>> {
        let creature = Filter::Types(Types::CREATURE);
        let land = Filter::Types(Types::LAND);
        let Condition::Is(host @ Objects::AttachedToOf(aura), first) = condition else {
            return None;
        };
        let &Effect::If {
            condition: second,
            then: either,
            otherwise: Some(creatures),
        } = then
        else {
            return None;
        };
        if first != creature || second != Condition::Is(host, land) {
            return None;
        }
        // The instructions that move the Aura to a permanent `of` these types.
        let moves = |effect: &Effect, of: Filter| {
            let &Effect::Sequence(
                &[
                    Effect::Choose {
                        player: Players::You,
                        among:
                            Objects::All {
                                zone: Zone::Battlefield,
                                filter:
                                    Filter::All(
                                        &[
                                            types,
                                            Filter::All(
                                                &[
                                                    Filter::Not(&Filter::OneOf(left)),
                                                    Filter::EnchantableByAll(enchanting),
                                                ],
                                            ),
                                        ],
                                    ),
                            },
                        optional: false,
                        ..
                    },
                    Effect::Attach {
                        objects,
                        to: Objects::Those,
                    },
                ],
            ) = effect
            else {
                return false;
            };
            types == of && *left == host && enchanting == aura && objects == *aura
        };
        let both = Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]);
        if !(moves(either, both) && moves(creatures, creature) && moves(otherwise?, land)) {
            return None;
        }
        let aura = self.objects(*aura);
        Some(vec![format!(
            "attach {aura} to another permanent of that type"
        )])
    }

    /// An Aura's enchant ability, such as "Enchant creature card in a graveyard" or "Enchant
    /// creature put onto the battlefield with this Aura": what its spell ability targets, with
    /// no effect ([CR 303.4a](https://yawgatog.com/resources/magic-rules/#R3034a)): "An Aura
    /// spell requires a target, which is defined by its enchant ability."
    pub(super) fn enchant(&mut self, ability: &Ability) -> Option<String> {
        if ability.kind() != AbilityKind::Spell || !says_nothing(ability.body()) {
            return None;
        }
        let &spec = ability.targets().first()?;
        let noun = self.target_noun(spec);
        let mut text = format!("Enchant {noun}");
        if spec.kind == crate::TargetKind::GraveyardCard {
            text.push_str(" in a graveyard");
        }
        if spec.with_this {
            text.push_str(" put onto the battlefield with ");
            text.push_str(&self.this);
        }
        Some(text)
    }

    /// [`Ctx::objects`], as an instruction that moves them names them: the card an Aura
    /// enchants in a graveyard is "enchanted creature card".
    pub(super) fn moved_card(&mut self, objects: Objects) -> String {
        let mut named = self.objects(objects);
        if objects == Objects::TriggeredOn && self.moves_what_died() && named == "that creature" {
            "that card".clone_into(&mut named);
        }
        match self.attached {
            Attached::Aura { card: true, .. } if objects == Objects::AttachedTo => {
                format!("{named} card")
            }
            Attached::Aura { .. }
            | Attached::Equipment
            | Attached::Fortification
            | Attached::Neither => named,
        }
    }
}
