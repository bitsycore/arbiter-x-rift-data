//! Tests of conditions.

use crate::*;

#[test]
fn reads_conditions() {
	assert_eq!(
		parse_effect("If you played this from your hand, draw 1."),
		Some(Effect::If {
			condition: Check::PlayedFromHand.into(),
			effect: Box::new(Effect::Draw { count: 1 }),
			otherwise: None,
		})
	);
	assert_eq!(
		parse_effect(
			"Give a friendly unit +1 Might this turn, then an additional +1 Might this turn if it is the only unit you control there."
		),
		Some(Effect::Then {
			steps: vec![
				Effect::Might {
					amount: 1,
					target: TargetKind::FRIENDLY_UNIT,
					minimum: 0
				},
				Effect::If {
					condition: Check::Alone { who: Subject::It }.into(),
					effect: Box::new(Effect::Might {
						amount: 1,
						target: TargetKind::IT,
						minimum: 0
					}),
					otherwise: None,
				},
			]
		})
	);
	let triggers = parse_trigger(
			"[Deathknell] — If I died alone, draw 1. (When I die, get the effect. I'm alone if there are no other friendly units here.)",
		)
		.unwrap();
	assert_eq!(triggers[0].when, When::DIES);
	assert_eq!(
		triggers[0].condition,
		Some(Check::Alone { who: Subject::Me }.into())
	);
	assert_eq!(triggers[0].effect, Effect::Draw { count: 1 });
	let triggers =
		parse_trigger("When you play me, if you control 3 or more other gear, draw 1.").unwrap();
	assert_eq!(
		triggers[0].condition,
		Some(Condition::at_least(Count::OtherGear, 3))
	);
	let triggers = parse_trigger("When you play me, if you control a Poro, draw 1.").unwrap();
	assert_eq!(
		triggers[0].condition,
		Some(Check::Tag { tag: "Poro".into() }.into())
	);
	assert_eq!(
		parse_effect("Draw 1 if your other units have total Might 5 or more."),
		Some(Effect::If {
			condition: Check::OtherMight { min: 5 }.into(),
			effect: Box::new(Effect::Draw { count: 1 }),
			otherwise: None,
		})
	);
	// "If you do" follows a cost, not a condition.
	assert_eq!(parse_condition("you do"), None);
}
