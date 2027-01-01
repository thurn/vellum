### The lines the inspector of a card prints under its face, and why a click on a card was
### refused.
###
### The rules at the top of hud.ftl hold here.

# Arena: Jid9FrYiQSs 12:33.5, AhTcvQ-lQQQ 20:59.0 (the heading over the original face beside a
# transformed permanent).
hud-inspector-transformed-from = Transformed From
# Arena: 92KeSu_ByBg 21:30, dozRqzCdFbc 25:35 (the heading over the back face beside a front
# face that can transform).
hud-inspector-transforms-into = Transforms Into

# Composed: the state lines under the face, in the web's order.
hud-inspector-level = Level { $level }
# Composed: `$sector` is the permanent's sector badge.
hud-inspector-sector = Sector: { $sector }

# Composed: one line for each sticker on the object. Arena has no stickers.
hud-inspector-sticker-name = Name sticker: “{ $words }”
hud-inspector-sticker-art = Art sticker { $place }
hud-inspector-sticker-ability = Ability sticker: { $text }
hud-inspector-sticker-size = Power and toughness sticker: { $size }
# Composed from the Oracle text of the effect that divides the defending creatures: the line on an
# attacker whose label is left or right.
hud-inspector-blocked-from-left = Can't be blocked this combat except by creatures with flying and creatures in the left pile
hud-inspector-blocked-from-right = Can't be blocked this combat except by creatures with flying and creatures in the right pile
# Composed: a color-changing effect replaces the colors printed on a spell or permanent.
hud-inspector-colorless = Colorless
hud-inspector-color = Current color { $colors }
# Composed: each tied color occurs on this many permanents.
hud-inspector-most-common = Most common { $colors } ({ $count })
hud-inspector-no-colors = No colored permanents
# Composed: an activated ability that checks the colors spent to activate it.
hud-inspector-spent = Spent { $colors }
hud-inspector-no-colors-spent = No colored mana spent
# Composed: as `hud-inspector-level`. `$value` is what a player chose.
hud-inspector-chosen = Chosen: { $value }
# Composed: a player chosen as the permanent entered.
hud-inspector-chosen-player = Chosen player: { $value }
# Composed: as `hud-inspector-level`. `$value` is what a player noted as they drafted,
# or the results of dice stored on a permanent.
hud-inspector-noted = Noted: { $value }
# Composed: as `hud-inspector-level`. `$card` is the card the permanent really is.
hud-inspector-copy = Copy. Card: { $card }
# Composed: as `hud-inspector-level`.
hud-inspector-phased-out = Phased out

# Arena: RwKoGGUmw2k 32:07.0 (Shadow reminder beside the inspected card).
hud-inspector-shadow = This creature can block or be blocked by only creatures with shadow.
# Arena: pE4XSNi-nZc 0:17.0, qF4GF-vfc8Y 0:47.5 (Defender keyword panel).
hud-inspector-defender = A creature with defender can't attack.
# Composed: as hud-inspector-shadow; not seen in Arena.
hud-inspector-fear = This creature can't be blocked except by artifact creatures and/or black creatures.
# Composed: as hud-inspector-shadow; not seen in Arena.
hud-inspector-intimidate = This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.
# Composed: as hud-inspector-shadow; not seen in Arena.
hud-inspector-skulk = This creature can't be blocked by creatures with greater power.
# Composed: as hud-inspector-shadow; not seen in Arena.
hud-inspector-horsemanship = This creature can't be blocked except by creatures with horsemanship.
# Composed: as hud-inspector-shadow; not seen in Arena.
hud-inspector-flanking = Whenever this creature becomes blocked by a creature without flanking, the blocking creature gets -1/-1 until end of turn.
# Composed: as hud-inspector-shadow; not seen in Arena.
hud-inspector-phasing = This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.
# Arena: KjeB9GiU-3c 1:04:54.0 (the last line of the note beside a hovered plotted card).
hud-inspector-entered-exile = Entered Exile this turn.
# Composed: as `hud-inspector-level`.
hud-inspector-may-play = May Play Until End of Turn
# Arena: VD56jU2JIbo 1:44.0 (the heading of airbend's reminder beside a hovered card).
hud-inspector-airbend = Airbend
# Arena: as `hud-inspector-airbend`.
hud-inspector-airbend-reminder = To airbend a permanent or card, exile it. If a card is exiled this way, its owner may cast it from exile by paying {"{2}"} rather than paying its mana cost.
# Arena: KjeB9GiU-3c 1:04:54.0 (the title of the note beside a hovered plotted card).
hud-inspector-plotted = Plotted
# Arena: as `hud-inspector-plotted` (the reminder under that title).
hud-inspector-plotted-reminder = This card may be cast as a sorcery on a later turn without paying its mana cost.
# Arena: T3rHEyTB-xw 16:27.3 (the title of the tip beside a raised card with mayhem in the hand fan).
hud-inspector-mayhem = Mayhem { $cost }
# Arena: T3rHEyTB-xw 16:27.3 (the reminder under that title).
hud-inspector-mayhem-reminder = You may cast this card from your graveyard for { $cost } if you discarded it this turn. Timing rules still apply.
# Arena: VBLoMG5n7uQ 23:23.5, 17:15.5 (the name and type line of the card that stands for one
# that is face down).
hud-inspector-face-down-card = Face Down Card
# Arena: as `hud-inspector-face-down-card`.
hud-inspector-face-down-type = Creature
# Composed: as `hud-inspector-face-down-type`, for a card that an effect puts onto the
# battlefield face down as an artifact creature.
hud-inspector-face-down-artifact-type = Artifact Creature
# Arena: as `hud-inspector-face-down-card` (its text in the chooser, for a card with disguise).
hud-inspector-face-down-ward = Ward {"{2}"}
# Arena: VBLoMG5n7uQ 18:24.0 (the note beside the card behind the viewer's face-down card).
hud-inspector-disguise = Disguise
# Arena: as `hud-inspector-disguise` (the reminder under that title).
hud-inspector-disguise-reminder = You may cast this card face down for {"{3}"} as a 2/2 creature with ward {"{2}"}. Turn it face up any time for its disguise cost.
# Composed: as `hud-inspector-level`. `$owner` is `hud-notices-you` or `hud-notices-opponent`.
hud-inspector-owner = Owner: { $owner }
# Composed: as `hud-inspector-level`. The power and toughness now, after the printed ones, with
# the arrow U+2192 between them.
hud-inspector-stats = { $printed_power }/{ $printed_toughness } → { $power }/{ $toughness }
# Composed: a permanent that became a creature has no printed numbers to compare.
hud-inspector-current-stats = { $power }/{ $toughness }
# Composed: after the cards' own words. Arena's recordings show no sacrifice at cleanup.
hud-inspector-sacrificed-at-cleanup = Sacrificed at the next cleanup step
# Composed: as `hud-inspector-level`.
hud-inspector-damage = Damage: { $damage }
# Composed: as `hud-inspector-level`.
hud-inspector-summoning-sick = Summoning sick
# Composed: as `hud-inspector-level`, for a spell on the stack.
hud-inspector-x = X = { $x }
# Composed: as `hud-inspector-x`. `$costs` is the names of the costs below, joined with commas.
hud-inspector-cast-with = Cast with { $costs }

# Composed: the name of an alternative or additional cost, as its keyword is written.
hud-inspector-paid-kicker = kicker
# Composed: distinguish the paid costs when a spell has two kicker abilities.
hud-inspector-paid-kicker-with = kicker { $costs }
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-sticker-kicker = sticker kicker
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-offspring = offspring
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-gift = gift
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-impending = impending
hud-inspector-paid-awaken = awaken
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-overload = overload
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-evoke = evoke
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-flashback = flashback
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-escape = escape
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-replicate = replicate
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-spectacle = spectacle
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-surge = surge
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-web-slinging = web-slinging
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-sneak = sneak
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-jump-start = jump-start
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-mayhem = mayhem
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-freerunning = freerunning
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-prowl = prowl
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-beam-me-up = beam me up
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-cleave = cleave
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-squad = squad
hud-inspector-paid-squad-with = squad { $count }
# Composed: as `hud-inspector-paid-kicker`, for the mana another player paid for assist.
hud-inspector-paid-assist = assist { $count }
# Composed: as `hud-inspector-paid-kicker`, for an additional cost with no keyword that may be paid
# any number of times.
hud-inspector-paid-repeated-with = { $cost } × { $count }
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-harmonize = harmonize
# Composed: as `hud-inspector-paid-kicker`.
hud-inspector-paid-conspire = conspire

# Composed: a line of its own on a spell that was cast beholding something. `$what` is what was
# beheld ("Dragon").
hud-inspector-beheld = { $what } beheld

# Composed: why a card can't be played or a creature can't attack. `$by` is the source's name.
hud-inspector-refusal-timing-by = Sorcery speed: { $by }
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-timing = Sorcery speed
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-land-played = Land played
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-mana = No mana
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-cost = Can't pay
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-target = No target
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-tapped = Tapped
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-summoning-sickness = Summoning sickness
# Composed: as `hud-inspector-refusal-timing-by`.
hud-inspector-refusal-cant-attack = Can't attack
# Composed as for attacking.
hud-inspector-refusal-cant-block = Can't block
# Composed. $by is the permanent that imposed the restriction.
hud-inspector-refusal-cant-attack-by = Can't attack because of { $by }
# Composed as for attacking. $by is the permanent that imposed the restriction.
hud-inspector-refusal-cant-block-by = Can't block because of { $by }
# Composed: a line on a creature that can't attack some opponents, such as under Mystic Barrier.
# `$by` is the permanents that keep it from attacking them.
hud-inspector-attack-limit = Can't attack others: { $by }
# Composed: as `hud-inspector-refusal-timing-by`. `$subtype` is a creature type.
hud-inspector-refusal-defender-needs = Defender needs { $subtype }

# Arena: yvNZVakbnrQ 34:30.5, 19:37.5 (beside a hovered card of a private look, a heading over a
# dim line).
hud-inspector-private = Private Information
# Arena: as `hud-inspector-private`.
hud-inspector-private-hidden = Only you can see this card. It's hidden to your opponent.

# Composed from the effect, the chosen source and the recipient, while damage waits.
hud-inspector-damage-you = you
hud-inspector-damage-opponent = your opponent
hud-inspector-damage-any = any recipient
hud-inspector-damage-previous = the chosen source
hud-inspector-damage-unnamed = the permanent
hud-inspector-damage-next = { $card }: The next damage from { $source } to { $player } is prevented.
hud-inspector-damage-all = { $card }: All damage from { $source } to { $player } is prevented.
hud-inspector-damage-amount = { $card }: The next { $count } damage from { $source } to { $player } is prevented.
# Composed from the resolved instruction, with the remaining amount and public names.
hud-inspector-damage-limited = { $card }: The next { $count } damage that would be dealt to { $player } this turn is dealt to { $target } instead.
# Composed from the resolved instruction for an attacking creature.
hud-inspector-damage-attacker = { $card }: All damage that { $source } would deal to { $player } this turn is dealt to { $target } instead.
# Composed from the resolved instruction for combat damage.
hud-inspector-damage-combat = { $card }: Prevent all combat damage that would be dealt to and dealt by { $target } this turn.
hud-inspector-damage-redirect = { $card }: Damage from { $source } to { $player } is redirected to { $target }.
hud-inspector-damage-also = { $card }: The next damage from { $source } to { $player } is also dealt to { $target }.
# Composed from the printed clause of cards such as Ophidian, once the effect applies.
hud-inspector-no-combat-damage = This creature assigns no combat damage this turn.
# Arena: 5kkWu5BExSs 23:41.0 (the title of the tip beside an inspected card that counts a party).
hud-inspector-party = Party ({ $size })
# Arena: as `hud-inspector-party` (the reminder under that title).
hud-inspector-party-reminder = Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.
# Arena: as `hud-inspector-party` (its last lines). `$types` is card text, "Cleric, Rogue".
hud-inspector-party-openings = Adding one of these types would increase party size: { $types }
