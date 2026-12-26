use rez_next_version::{Version, VersionRange};

#[test]
fn upstream_membership_distinguishes_prefix_exact_and_closed_intervals() {
    let release = Version::parse("3.9").unwrap();
    let patch = Version::parse("3.9.1").unwrap();
    assert!(release.cmp_components(&patch).is_lt());
    assert!(
        VersionRange::parse("3.9|3.11")
            .unwrap()
            .contains_rez(&patch)
    );
    assert!(!VersionRange::parse("==3.9").unwrap().contains_rez(&patch));
    let interval = VersionRange::parse("3.7..3.9").unwrap();
    assert!(interval.contains_rez(&release));
    assert!(!interval.contains_rez(&patch));
    assert!(!interval.contains(&release));
    assert!(
        !VersionRange::parse("3.7+<3.9")
            .unwrap()
            .contains_rez(&release)
    );
}

#[test]
fn alternatives_and_exclusions_use_separate_bounds() {
    let range = VersionRange::parse("1.0..2.0,!=1.5|3.9..3.11").unwrap();
    for text in ["1.0", "1.5.1", "2.0", "3.9.2", "3.11"] {
        assert!(range.contains_rez(&Version::parse(text).unwrap()), "{text}");
    }
    for text in ["1.5", "2.0.1", "3.8", "3.11.1"] {
        assert!(
            !range.contains_rez(&Version::parse(text).unwrap()),
            "{text}"
        );
    }
}
