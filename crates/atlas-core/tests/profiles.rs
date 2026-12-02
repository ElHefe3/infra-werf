//! Profiles (T072): strict is today's policy; balanced and open loosen only
//! limits and never a fixed rule.
use atlas_core::policy::Policy;
use atlas_core::profiles::Profile;
use serde_json::Value;

#[test]
fn strict_is_the_default_policy_and_loosens_nothing() {
    assert_eq!(Profile::Strict.policy(), Policy::strict());
    assert!(Profile::Strict.policy().loosened().is_empty());
    assert_eq!(Policy::strict().profile(), Some(Profile::Strict));
}

#[test]
fn every_profile_is_a_valid_policy_that_round_trips() {
    for profile in Profile::ALL {
        let policy = profile.policy();
        assert!(policy.check().is_ok(), "{}", profile.word());
        assert_eq!(Policy::from_json(&policy.to_json()).unwrap(), policy);
        assert_eq!(policy.profile(), Some(profile));
    }
}

#[test]
fn balanced_and_open_loosen_something_and_open_is_never_tighter_than_balanced() {
    let balanced = serde_json::to_value(Profile::Balanced.policy()).unwrap();
    let open = serde_json::to_value(Profile::Open.policy()).unwrap();
    let strict = serde_json::to_value(Profile::Strict.policy()).unwrap();
    assert!(!Profile::Balanced.policy().loosened().is_empty());
    assert!(Profile::Open.policy().loosened().len() >= Profile::Balanced.policy().loosened().len());
    fn numbers(prefix: String, a: &Value, b: &Value, c: &Value, bad: &mut Vec<String>) {
        match (a, b, c) {
            (Value::Object(a), Value::Object(b), Value::Object(c)) => {
                for (k, v) in a {
                    numbers(format!("{prefix}.{k}"), v, &b[k], &c[k], bad);
                }
            }
            (Value::Number(s), Value::Number(m), Value::Number(o)) => {
                let (s, m, o) = (
                    s.as_f64().unwrap(),
                    m.as_f64().unwrap(),
                    o.as_f64().unwrap(),
                );
                // A minimum may only go down and a maximum only up; either way
                // each step is no tighter than the one before.
                let down = prefix.ends_with("min_minutes");
                let ok = if down {
                    s >= m && m >= o
                } else {
                    s <= m && m <= o
                };
                if !ok {
                    bad.push(prefix);
                }
            }
            _ => {}
        }
    }
    let mut bad = Vec::new();
    numbers(String::new(), &strict, &balanced, &open, &mut bad);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn no_profile_touches_a_fixed_rule_or_a_choice_made_one_at_a_time() {
    for profile in Profile::ALL {
        let p = profile.policy();
        assert!(
            !p.manifest.plugin_may_request_terminal,
            "{}",
            profile.word()
        );
        assert!(p.packs.allowed_programs.is_empty());
        assert!(p.capabilities.extra.is_empty());
        assert!(!p.elevation.exception_covers_all_actions);
        assert!(p.view.owner_level_connect_origins.is_empty());
    }
}

#[test]
fn a_single_changed_value_is_reported_by_name_with_its_default() {
    let mut p = Policy::strict();
    p.schedule.min_minutes = 1;
    let report = p.loosened();
    assert_eq!(report.len(), 1);
    assert_eq!(
        (
            report[0].setting.as_str(),
            report[0].default.as_str(),
            report[0].current.as_str()
        ),
        ("schedule.min_minutes", "5", "1")
    );
    assert_eq!(p.profile(), None, "one changed value is a custom policy");
}
