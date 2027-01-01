//! Triggered abilities: their openings ("When …"), optional and paid effects, modes.

use super::*;

/// The openings of a trigger (lower case) and what each watches. The first that starts the
/// line wins: a longer opening stands before the one it begins with.
const WHENS: [(&str, &[When]); 67] = [
	("when you play a token unit, ", &[When::YOU_PLAY_TOKEN]),
	("when you recycle a rune, ", &[When::YOU_RECYCLE_RUNE]),
	("when you attach an equipment to me, ", &[When::EQUIPPED]),
	// Legends (see LEGEND_ONLY).
	("when you win a combat, ", &[When::WIN_COMBAT]),
	("when you conquer, ", &[When::CONQUER]),
	("when you hold, ", &[When::HOLD]),
	("when you or an ally hold, ", &[When::HOLD]),
	("when you conquer or hold, ", &[When::CONQUER, When::HOLD]),
	("when you play me, ", &[When::PLAYED]),
	(
		"when you play me from face down, ",
		&[When::PLAYED_FROM_FACEDOWN],
	),
	(
		"when you play this from face down, ",
		&[When::PLAYED_FROM_FACEDOWN],
	),
	// Gear with Deploy at a battlefield.
	(
		"when you play this or when you conquer here, ",
		&[When::PLAYED, When::CONQUER],
	),
	// Gear says "this".
	("when you play this, ", &[When::PLAYED]),
	("when i move, ", &[When::MOVE]),
	(
		"when i move to a battlefield, ",
		&[When::MOVE_TO_BATTLEFIELD],
	),
	// Battlefields: "here" abilities belong to whoever holds or conquers it.
	("when you hold here, ", &[When::HOLD]),
	("when you conquer here, ", &[When::CONQUER]),
	("when i attack or defend, ", &[When::ATTACK, When::DEFEND]),
	("when i attack, ", &[When::ATTACK]),
	("when i defend, ", &[When::DEFEND]),
	("when i conquer, ", &[When::CONQUER]),
	// rules: trigger.conquer-open.
	(
		"when i conquer a battlefield that was uncontrolled, ",
		&[When::CONQUER_OPEN],
	),
	// rules: combat.one-on-one (the check is added below).
	(
		"when i attack or defend one on one, ",
		&[When::ATTACK, When::DEFEND],
	),
	("when i hold, ", &[When::HOLD]),
	("when i win a combat, ", &[When::WIN_COMBAT]),
	("when a combat that i was in ends, ", &[When::COMBAT_END]),
	// Gear with Deploy.
	("when you win a combat here, ", &[When::WIN_COMBAT]),
	("when i die, ", &[When::DIES]),
	// rules: trigger.discarded.
	("when you discard me, ", &[When::DISCARDED]),
	(
		"when this is played, discarded, or killed, ",
		&[When::PLAYED, When::DISCARDED, When::DIES],
	),
	("when i become exhausted, ", &[When::EXHAUSTED]),
	// rules: trigger.buffed.
	("when you buff me, ", &[When::BUFFED]),
	(
		"when you buff a friendly unit, ",
		&[When::FRIENDLY_UNIT_BUFFED],
	),
	// rules: trigger.chosen.
	(
		"when you choose or ready me, ",
		&[When::CHOSEN, When::READIED],
	),
	(
		"when you play me or when i become exhausted, ",
		&[When::PLAYED, When::EXHAUSTED],
	),
	// Battlefields: the player who hid the card.
	("when you hide a card here, ", &[When::HIDE_HERE]),
	// Battlefields: the player who played the unit (rules: trigger.played-here).
	("when a player plays a unit here, ", &[When::PLAYED_HERE]),
	(
		"when a player plays a non-token unit here, ",
		&[PLAYED_HERE_NON_TOKEN],
	),
	// Battlefields: the owner of the hand (rules: trigger.returned-here).
	(
		"when a unit here is returned to a player's hand, ",
		&[When::RETURNED_HERE],
	),
	// rules: trigger.by-you.
	(
		"when you [stun] an enemy unit at a battlefield, ",
		&[When::watch(
			On::YouStun,
			TargetKind::new(Chooses::Unit, Side::Enemy, TargetPlace::Battlefield, false),
		)],
	),
	(
		"when you stun an enemy unit, ",
		&[When::watch(On::YouStun, TargetKind::ENEMY_UNIT)],
	),
	(
		"when you stun one or more enemy units, ",
		&[When::watch(On::YouStun, TargetKind::ENEMY_UNIT)],
	),
	(
		"when you reduce the might of an enemy unit here by 1 or more, ",
		&[When::watch(On::YouWeaken, TargetKind::ENEMY_UNIT_HERE)],
	),
	(
		"when you move an enemy unit, ",
		&[When::watch(On::YouMove, TargetKind::ENEMY_UNIT)],
	),
	// Battlefields: the attacker.
	("when combat starts here, ", &[When::COMBAT_START]),
	// Battlefields: the defender controls it (rules: trigger.defend-here).
	("when you defend here, ", &[When::DEFEND]),
	// Two openings joined by "or".
	(
		"when you play me or when i hold, ",
		&[When::PLAYED, When::HOLD],
	),
	(
		"when you play me or when i attack, ",
		&[When::PLAYED, When::ATTACK],
	),
	(
		"when you play me or i attack, ",
		&[When::PLAYED, When::ATTACK],
	),
	(
		"when you play me or at the start of your beginning phase, ",
		&[When::PLAYED, When::START_OF_TURN],
	),
	(
		"when you play this or at the start of your beginning phase, ",
		&[When::PLAYED, When::START_OF_TURN],
	),
	("when i conquer or hold, ", &[When::CONQUER, When::HOLD]),
	// Sett, Brawler: both moments.
	(
		"when i'm played and when i conquer, ",
		&[When::PLAYED, When::CONQUER],
	),
	(
		"at the start of your beginning phase, ",
		&[When::START_OF_TURN],
	),
	("at the end of your turn, ", &[When::END_OF_TURN]),
	// rules: trigger.empowered.
	("when i become [empowered], ", &[When::BECOMES_EMPOWERED]),
	// rules: trigger.you-banish.
	("when you banish a card you own, ", &[When::YOU_BANISH]),
	// rules: trigger.you-empower.
	(
		"when you empower something else, ",
		&[When::YOU_EMPOWER_OTHER],
	),
	// rules: trigger.you-hide.
	("when you hide a card, ", &[When::YOU_HIDE]),
	// rules: trigger.you-spend-buff, trigger.you-discard, trigger.you-recycle,
	// trigger.opponent-scores.
	("when you spend a buff, ", &[When::YOU_SPEND_BUFF]),
	("when you discard one or more cards, ", &[When::YOU_DISCARD]),
	("when you recycle one or more cards, ", &[When::YOU_RECYCLE]),
	("when an opponent scores, ", &[When::OPPONENT_SCORES]),
	// rules: trigger.chosen ("it" is the unit readied).
	(
		"when you ready a friendly unit, ",
		&[When::watch(On::Readied, TargetKind::FRIENDLY_UNIT)],
	),
	// rules: condition.left-battlefield (the check is added below).
	("when i move from a battlefield, ", &[When::MOVE]),
	// rules: trigger.ready.
	("when i become ready, ", &[When::BECOMES_READY]),
	// Battlefields (rules: trigger.move-from-here).
	("when a unit moves from here, ", &[When::MOVES_FROM_HERE]),
];

/// Parses "When you play me, deal 1 to an enemy unit." style lines into triggers.
pub(super) fn parse_trigger(line: &str) -> Option<Vec<Trigger>> {
	if let Some(when) = once_per_turn(line) {
		let mut triggers = parse_trigger(&when)?;
		for trigger in &mut triggers {
			trigger.once_per_turn = true;
		}
		return Some(triggers);
	}
	// "The third time I move in a turn, …" (rules: trigger.nth-move): a move trigger that
	// checks how many times I moved this turn.
	if let Some(rest) = line.trim().strip_prefix("The ")
		&& let Some((nth, effect)) = rest.split_once(" time I move in a turn, ")
		&& let Some(times) = ["second", "third", "fourth", "fifth"]
			.iter()
			.position(|word| *word == nth)
	{
		let mut triggers = parse_trigger(&format!("When I move, {effect}"))?;
		for trigger in &mut triggers {
			trigger.condition = gated(
				trigger.condition.take(),
				Check::Moves {
					at_least: false,
					who: Subject::Me,
					times: times as u8 + 2,
				},
			);
		}
		return Some(triggers);
	}
	// "If you control fewer runes than an opponent at the start of your Beginning Phase, give me
	// +1 Might this turn.": the condition of that trigger.
	if let Some(rest) = line.trim().strip_prefix("If ")
		&& let Some((condition, effect)) =
			rest.split_once(" at the start of your Beginning Phase, ")
	{
		return parse_trigger(&format!(
			"At the start of your Beginning Phase, if {condition}, {effect}"
		));
	}
	let mut line = line.trim();
	// "While you control this battlefield, when you play a spell, …" (battlefields): when a
	// player plays one, if that player controls it (rules: trigger.player-plays).
	if let Some(rest) = line.strip_prefix("While you control this battlefield, when you play ") {
		let mut triggers = parse_trigger(&format!("When you play {rest}"))?;
		for trigger in &mut triggers {
			let On::YouPlay(filter) = trigger.when.on else {
				return None;
			};
			trigger.when = When::me(On::PlayerPlays(filter));
			let controls = Condition::from(Check::ControlsThisBattlefield);
			trigger.condition = Some(match trigger.condition.take() {
				Some(condition) => controls.and(condition),
				None => controls,
			});
		}
		return Some(triggers);
	}
	// "When you play me to a battlefield, …": a play trigger that checks where I was played.
	let rewritten;
	if let Some(rest) = line
		.to_ascii_lowercase()
		.strip_prefix("when you play me to a battlefield, ")
		.map(str::len)
	{
		rewritten = format!(
			"When you play me, if you play me to a battlefield, {}",
			&line[line.len() - rest..]
		);
		line = &rewritten;
	}
	// "When you play me from face down on your turn, …": the turn is checked as it triggers.
	let rewritten_turn;
	if let Some(rest) = line
		.to_ascii_lowercase()
		.strip_prefix("when you play me from face down on your turn, ")
		.map(str::len)
	{
		rewritten_turn = format!(
			"When you play me from face down, if it's your turn, {}",
			&line[line.len() - rest..]
		);
		line = &rewritten_turn;
	}
	// "When you play your second card in a turn, …": the cards played this turn are counted as
	// it triggers (the one just played included).
	// "At start of your Beginning Phase, draw 1 if you have one or fewer cards in your hand.": the
	// condition written last.
	let rewritten_late_if;
	if let Some(rest) = line.strip_prefix("At start of your Beginning Phase, ")
		&& let Some((effect, condition)) = rest.trim_end_matches('.').rsplit_once(" if ")
	{
		rewritten_late_if =
			format!("At the start of your Beginning Phase, if {condition}, {effect}.");
		line = &rewritten_late_if;
	}
	let rewritten_nth;
	let lower_line = line.to_ascii_lowercase();
	for (nth, count) in [("first", 1), ("second", 2), ("third", 3)] {
		let rest = [" in a turn, ", " each turn, "].iter().find_map(|tail| {
			lower_line
				.strip_prefix(&format!("when you play your {nth} card{tail}"))
				.map(str::len)
		});
		if let Some(rest) = rest {
			rewritten_nth = format!(
				"When you play a card, if you've played exactly {count} cards this turn, {}",
				&line[line.len() - rest..]
			);
			line = &rewritten_nth;
			break;
		}
	}
	// "When you conquer here with one or more [Mighty] units, …": the units are counted as it
	// triggers.
	let rewritten_mighty;
	if let Some(rest) = line
		.to_ascii_lowercase()
		.strip_prefix("when you conquer here with one or more [mighty] units, ")
		.map(str::len)
	{
		rewritten_mighty = format!(
			"When you conquer here, if you control one or more [Mighty] units here, {}",
			&line[line.len() - rest..]
		);
		line = &rewritten_mighty;
	}
	let mut level = None;
	let mut legion = false;
	if let Some((name, value, rest)) = leading_keyword(line) {
		match (name, value) {
			("Level", Some(value)) => {
				level = Some(value);
				line = rest.strip_prefix("[>]").unwrap_or(rest).trim_start();
			}
			("Legion", None) => {
				legion = true;
				line = rest.trim_start_matches(['—', '-', ' ']);
			}
			("Deathknell", None) => {
				let effect_text = rest
					.trim_start()
					.trim_start_matches("[>]")
					.trim_start_matches(['—', '-', ' ']);
				// "If I died alone, draw 1.": checked as it triggers (rule 383.2.a.1).
				let (condition, effect_text) = split_condition(effect_text);
				let (effect, optional) = optional_effect(effect_text)?;
				return Some(vec![Trigger {
					when: When::DIES,
					effect,
					optional,
					condition,
					once_per_turn: false,
				}]);
			}
			_ => return None,
		}
	}
	let lower = line.to_ascii_lowercase();
	let watched;
	let seen;
	let mut watch_check = None;
	let mut play_condition = None;
	let (whens, effect_text) = match WHENS.iter().find_map(|(prefix, whens)| {
		lower
			.starts_with(prefix)
			.then(|| (*whens, &line[prefix.len()..]))
	}) {
		Some(found) => found,
		// "When you play a spell that costs {5} or more, …".
		None => match you_play(&lower) {
			Some((filter, length)) => {
				watched = [When::you_play(filter)];
				(&watched[..], &line[length..])
			}
			None => match opponent_plays(&lower) {
				Some((filter, length, condition)) => {
					watched = [When::opponent_plays(filter)];
					play_condition = condition;
					(&watched[..], &line[length..])
				}
				None => match watch_opening(&lower) {
					Some((whens, length, check)) => {
						seen = whens;
						watch_check = check;
						(&seen[..], &line[length..])
					}
					None => (legion || level.is_some()).then_some((&[When::PLAYED][..], line))?,
				},
			},
		},
	};
	// "they may move another unit they control here to its base": "they" played the unit and
	// control the trigger.
	let they;
	let effect_text = if whens.iter().all(|when| when.on == On::PlayedHere) {
		they = effect_text.replacen("they may ", "you may ", 1).replace(
			"another unit they control here to its base",
			"another friendly unit here to base",
		);
		they.as_str()
	} else if lower.starts_with("when one or more friendly units attack here, ")
		&& effect_text.contains(" one of them ")
	{
		// "give one of them +2 Might this turn": every friendly unit here is attacking.
		they = effect_text.replacen(" one of them ", " a friendly unit here ", 1);
		they.as_str()
	} else if whens.iter().all(|when| when.on == On::ReturnedHere) {
		// "that player may pay {1} to …": the owner of the hand controls the trigger.
		they = effect_text.replacen("that player may ", "you may ", 1);
		they.as_str()
	} else {
		effect_text
	};
	// "When you play me, if you control 3 or more other gear, draw 1." (rule 383.2.a.1).
	let (condition, effect_text) = split_condition(effect_text);
	let mut condition = match (play_condition, condition) {
		(Some(_), Some(_)) => return None,
		(play, condition) => play.or(condition),
	};
	if legion {
		condition = gated(condition, Check::Legion);
	}
	if let Some(xp) = level {
		condition = gated(condition, Check::Level { xp });
	}
	if let Some(check) = watch_check {
		condition = gated(condition, check);
	}
	if lower.starts_with("when i move from a battlefield, ") {
		condition = gated(condition, Check::LeftBattlefield { who: Subject::Me });
	}
	if lower.starts_with("when i attack or defend one on one, ") {
		condition = gated(condition, Check::OneOnOne { who: Subject::Me });
	}
	// "It" is the played card, or the unit a watcher saw ("When a friendly unit attacks, give
	// it +1 Might this turn."; not "one or more").
	let given_it = whens.iter().all(|when| {
		matches!(when.on, On::OpponentPlays(_)) || (!when.is_mine() && when.together == 0)
	});
	let (mut effect, optional) = if given_it {
		optional_effect(effect_text)
			.or_else(|| paid_given_it(effect_text))
			.or_else(|| Some((given_it_effect(effect_text)?, false)))?
	} else {
		optional_effect(effect_text)?
	};
	// "When you [Stun] an enemy unit at a battlefield, you may move me to that battlefield": the
	// stunned unit's battlefield.
	if whens.iter().all(|when| when.on == On::YouStun)
		&& let Effect::Move { to, .. } = &mut effect
		&& *to == MoveTo::Here
	{
		*to = MoveTo::There;
	}
	Some(
		whens
			.iter()
			.map(|when| Trigger {
				when: *when,
				effect: effect.clone(),
				optional,
				condition: condition.clone(),
				once_per_turn: false,
			})
			.collect(),
	)
}

/// "you may pay [Body] and exhaust this to ready it": a cost paid as it resolves, then an
/// instruction on the object a watcher saw ("it").
pub(super) fn paid_given_it(text: &str) -> Option<(Effect, bool)> {
	let rest = text.trim().strip_prefix("you may ")?;
	let (energy, power, exhaust, rest) = paid_prefix(rest)?;
	let effect = Effect::Pay {
		xp: 0,
		energy,
		power,
		exhaust,
		effect: Box::new(given_it_effect(rest)?),
	};
	Some((effect, true))
}

/// "when a friendly unit attacks, ", "when another friendly unit dies, ", "when a stunned enemy
/// unit here dies, ", "when one or more friendly units attack here, " (lowercase): something
/// that happens to other objects, read word by word (the subject as a target with a filter, then
/// the verb). The triggers and the length of the prefix.
pub(super) fn watch_opening(lower: &str) -> Option<(Vec<When>, usize, Option<Check>)> {
	const VERBS: [(&str, &str, &[On]); 8] = [
		("becomes exhausted", "become exhausted", &[On::Exhausted]),
		// rules: trigger.mighty.
		("becomes [mighty]", "become [mighty]", &[On::BecameMighty]),
		(
			"attacks or defends",
			"attack or defend",
			&[On::Attack, On::Defend],
		),
		("attacks", "attack", &[On::Attack]),
		("defends", "defend", &[On::Defend]),
		("dies", "die", &[On::Dies]),
		(
			"moves to a battlefield",
			"move to a battlefield",
			&[On::MoveToBattlefield],
		),
		("moves", "move", &[On::Move]),
	];
	let rest = lower.strip_prefix("when ")?;
	let (clause, _) = rest.split_once(", ")?;
	let length = "when ".len() + clause.len() + ", ".len();
	// "When a friendly unit attacks or defends alone" (checked with "it" as it triggers), "when
	// an enemy unit dies while I'm at a battlefield".
	let (clause, check) = if let Some(clause) = clause.strip_suffix(" alone") {
		(clause, Some(Check::Alone { who: Subject::It }))
	} else if let Some(clause) = clause.strip_suffix(" while i'm at a battlefield") {
		(
			clause,
			Some(Check::AtBattlefield {
				who: Subject::Me,
				controlled: false,
			}),
		)
	} else {
		(clause, None)
	};
	let (plural, clause) = match clause.strip_prefix("one or more ") {
		Some(clause) => (true, clause),
		None => (false, clause),
	};
	let (subject, ons) = VERBS.iter().find_map(|(single, many, ons)| {
		let verb = if plural { many } else { single };
		// "… attack here": the place belongs to the subject.
		if let Some(subject) = clause.strip_suffix(&format!(" {verb} here")) {
			return Some((format!("{subject} here"), *ons));
		}
		Some((clause.strip_suffix(&format!(" {verb}"))?.to_string(), *ons))
	})?;
	let subject = if plural {
		format!("a {}", subject.replacen("units", "unit", 1))
	} else {
		subject
	};
	// "When one of your units becomes [Mighty]".
	let subject = match subject.as_str() {
		"one of your units" => "a friendly unit".to_string(),
		_ => subject,
	};
	let (mut subject, mut filter) = strip_filter(&subject).unwrap_or((subject, TargetFilter::NONE));
	// "another non-Recruit unit you control": not that printed tag.
	if let Some(at) = subject.find(" non-")
		&& let Some(word) = subject[at + " non-".len()..].split(' ').next()
		&& word != "token"
		&& let Some(tag) = capitalized(word).as_deref().and_then(Tag::new)
	{
		let end = at + " non-".len() + word.len();
		subject.replace_range(at..end, "");
		filter.not_tag = Some(tag);
	}
	// "a stunned enemy unit", "a token unit you control".
	for adjective in [
		"stunned",
		"damaged",
		"exhausted",
		"ready",
		"token",
		"buffed",
	] {
		let Some(at) = subject.find(&format!(" {adjective} ")) else {
			continue;
		};
		subject.replace_range(at..at + adjective.len() + 1, "");
		match adjective {
			"stunned" => filter.stunned = true,
			"damaged" => filter.damaged = true,
			"exhausted" => filter.exhausted = Some(true),
			"ready" => filter.exhausted = Some(false),
			"buffed" => filter.buffed = true,
			_ => filter.token = true,
		}
	}
	let who = parse_target(&subject)?;
	if who == TargetKind::ME || who == TargetKind::IT {
		return None;
	}
	let whens = ons
		.iter()
		.map(|on| When {
			on: *on,
			who,
			filter,
			together: u8::from(plural),
		})
		.collect();
	Some((whens, length, check))
}

/// "when you play a spell, ", "when you play a card with energy cost {7} or more, ", "when you
/// play a card from face down, ", "when you play a spell on an opponent's turn, " (lowercase):
/// the filter and the length of the prefix.
pub(super) fn you_play(lower: &str) -> Option<(PlayFilter, usize)> {
	let rest = lower.strip_prefix("when you play ")?;
	let (subject, _) = rest.split_once(", ")?;
	let length = "when you play ".len() + subject.len() + ", ".len();
	let mut filter = PlayFilter::default();
	let mut text = subject;
	if let Some(rest) = text.strip_suffix(" on an opponent's turn") {
		filter.opponent_turn = true;
		text = rest;
	}
	if let Some(rest) = text.strip_suffix(" during a showdown") {
		filter.showdown = true;
		text = rest;
	}
	for suffix in [" from face down", " from [hidden]"] {
		if let Some(rest) = text.strip_suffix(suffix) {
			filter.facedown = true;
			text = rest;
		}
	}
	let (kind, more) = text.split_once(' ').map_or((text, ""), |(a, b)| (a, b));
	// "another unit": not the watcher's own play.
	filter.other = kind == "another";
	let (kind, more) = match kind {
		"a" | "an" | "another" => more.split_once(' ').map_or((more, ""), |(a, b)| (a, b)),
		_ => return None,
	};
	filter.card_type = match kind {
		"card" => None,
		"spell" => Some(CardType::Spell),
		"unit" => Some(CardType::Unit),
		"gear" => Some(CardType::Gear),
		_ => return None,
	};
	let braces =
		|text: &str| -> Option<u32> { text.strip_prefix('{')?.strip_suffix('}')?.parse().ok() };
	// "a gear with [Deploy]".
	let more = match more
		.strip_prefix("with [")
		.and_then(|rest| rest.strip_suffix(']'))
		.and_then(Keyword::parse)
	{
		Some(keyword) => {
			filter.keyword = Some(keyword);
			""
		}
		None => more,
	};
	if !more.is_empty() {
		if let Some(cost) = more
			.strip_prefix("that costs ")
			.or_else(|| more.strip_prefix("with energy cost "))
			.and_then(|rest| rest.strip_suffix(" or more"))
		{
			filter.min_energy = Some(braces(cost)?);
		} else {
			let cost = more
				.strip_prefix("with power cost ")?
				.strip_suffix(" or more")?;
			let count = cost.matches("[rainbow]").count() as u32;
			if count == 0 || !cost.replace("[rainbow]", "").is_empty() {
				return None;
			}
			filter.min_power = Some(count);
		}
	}
	Some((filter, length))
}

/// "when an opponent plays a unit, ", "when an opponent plays a unit while i'm at a battlefield, "
/// (lowercase): the filter, the length of the prefix and the condition checked as it triggers.
pub(super) fn opponent_plays(lower: &str) -> Option<(PlayFilter, usize, Option<Condition>)> {
	let rest = lower.strip_prefix("when an opponent plays ")?;
	let (subject, _) = rest.split_once(", ")?;
	let length = "when an opponent plays ".len() + subject.len() + ", ".len();
	let (subject, condition) = match subject.strip_suffix(" while i'm at a battlefield") {
		Some(subject) => (
			subject,
			Some(
				Check::AtBattlefield {
					who: Subject::Me,
					controlled: false,
				}
				.into(),
			),
		),
		None => (subject, None),
	};
	let (filter, _) = you_play(&format!("when you play {subject}, "))?;
	Some((filter, length, condition))
}

/// Trigger openings that name the player, read only on legends (a unit says "When I conquer").
pub(super) const LEGEND_ONLY: [&str; 5] = [
	"when you win a combat, ",
	"when you conquer, ",
	"when you hold, ",
	"when you or an ally hold, ",
	"when you conquer or hold, ",
];

/// One mode of "choose one —": "Pay [Chaos] to draw 1." (paid as it resolves, if it can be) or
/// an instruction. A mode that is optional or has a target is not read yet.
pub(super) fn mode_effect(text: &str) -> Option<Effect> {
	let mut lower = text.to_string();
	if let Some(first) = lower.get_mut(..1) {
		first.make_ascii_lowercase();
	}
	let effect = match paid_prefix(&lower) {
		Some((energy, power, exhaust, rest)) => Effect::Pay {
			xp: 0,
			energy,
			power,
			exhaust,
			effect: Box::new(parse_effect(rest)?),
		},
		None => parse_effect(text)?,
	};
	effect.slots().is_empty().then_some(effect)
}

/// A triggered ability's effect, and whether it is optional ("you may"). Its targets are asked
/// one at a time as it goes on the chain.
pub(super) fn optional_effect(text: &str) -> Option<(Effect, bool)> {
	let text = text.trim();
	// "choose one — • Play a Gold gear token exhausted. • Pay [Chaos] to draw 1." (the "•" lines
	// are joined to the line that opens them, see `convert`): rules 355.3, 403.2.
	if let Some(modes) = text.strip_prefix("choose one —") {
		let one = modes
			.split('•')
			.map(str::trim)
			.filter(|mode| !mode.is_empty())
			.map(mode_effect)
			.collect::<Option<Vec<_>>>()?;
		return (one.len() >= 2).then_some((
			Effect::Choose {
				one,
				count: 1,
				fresh: false,
			},
			false,
		));
	}
	if let Some(rest) = text
		.strip_prefix("you may ")
		.or_else(|| text.strip_prefix("You may "))
		&& let Some((action, then)) = rest.split_once(". If you do, ")
	{
		if action.starts_with("pay ") {
			return optional_effect(&format!("you may {action} to {then}"));
		}
		let action = parse_effect(action)?;
		let effect = parse_effect(then)?;
		// What follows has nothing to choose (it may refer to me).
		if !effect.slots().is_empty() || effect.kinds().contains(&TargetKind::IT) {
			return None;
		}
		let effect = Effect::IfYouDo {
			cost: false,
			action: Box::new(action),
			effect: Box::new(effect),
		};
		return Some((effect, true));
	}
	if let Some(rest) = text
		.strip_prefix("you may ")
		.or_else(|| text.strip_prefix("You may "))
		&& let Some(effect) = recycle_to_play(rest)
	{
		return Some((effect, true));
	}
	// "you may draw 1 or buff me": one of the two, or neither (rules 355.3, 403.2).
	if let Some(rest) = text
		.strip_prefix("you may ")
		.or_else(|| text.strip_prefix("You may "))
		&& parse_effect(rest).is_none()
		&& let Some((first, second)) = rest.trim_end_matches('.').split_once(" or ")
		&& let Some(first) = mode_effect(first)
		&& let Some(second) = mode_effect(second)
	{
		return Some((
			Effect::Choose {
				one: vec![first, second],
				count: 1,
				fresh: false,
			},
			true,
		));
	}
	let (effect, optional) = match text
		.strip_prefix("you may ")
		.or_else(|| text.strip_prefix("You may "))
	{
		// "you may spend a buff to draw 1" (rules: buff.spend, trigger.cost).
		Some(rest) if rest.starts_with("spend a buff to ") => (
			Effect::IfYouDo {
				action: Box::new(Effect::SpendBuff),
				cost: true,
				effect: Box::new(parse_effect(&rest["spend a buff to ".len()..])?),
			},
			true,
		),
		// "you may pay {1} to draw 1", "you may exhaust me to draw 1".
		Some(rest) => match paid_prefix(rest) {
			Some((energy, power, exhaust, rest)) => (
				Effect::Pay {
					xp: 0,
					energy,
					power,
					exhaust,
					effect: Box::new(match rest.trim_end_matches('.') {
						// "you may pay [Fury] to play me": what is paid is its cost (rules:
						// play.by-effect).
						"play me" => Effect::Play {
							or_base: false,
							here: false,
							under: None,
							target: TargetKind::ME,
							cost: PlayCost::Ignore,
							to_base: false,
							anywhere: false,
							recycle: false,
							same_place: false,
							to_yours: false,
							reduce: None,
						},
						rest => parse_effect(rest)?,
					}),
				},
				true,
			),
			None => (parse_effect(rest)?, true),
		},
		None => (parse_effect(text)?, false),
	};
	// A trigger asks each of its targets in turn as it goes on the chain.
	Some((effect, optional))
}
