use hub_core::{Action, Class, Code, Operation, Preferences, Report, Settings};

#[test]
fn edits_publish_only_valid_snapshots() {
    let mut settings = Settings::new(Preferences::default());
    let initial = settings.snapshot();
    assert_eq!(initial.max_refreshes(), 3);
    assert_eq!(Preferences::validate(3).unwrap(), initial);
    let first = settings.replace(1).unwrap();
    assert_eq!(settings.snapshot(), first);
    for value in [2, 2] {
        let updated = settings.replace(value).unwrap();
        assert_eq!(updated.max_refreshes(), 2);
        assert_eq!(settings.snapshot(), updated);
    }
    let prior = settings.snapshot();
    for invalid in [i64::MIN, -1, 0, 4, 257, i64::MAX] {
        let expected = Report {
            code: Code::InvalidPreference,
            class: Class::InvalidInput,
            operation: Operation::ValidateSettings,
            actions: vec![Action::Correct],
        };
        assert_eq!(
            Preferences::validate(invalid).unwrap_err().report(),
            expected
        );
        assert_eq!(settings.replace(invalid).unwrap_err().report(), expected);
        assert_eq!(settings.snapshot(), prior);
    }
    assert_eq!(first.max_refreshes(), 1);
    assert_eq!(initial.max_refreshes(), 3);
    assert_eq!(Settings::new(first).snapshot(), first);
}
