use std::path::Path;

use rez_next_package::{Package, PackageInstallLayout, Requirement};
use rez_next_version::Version;

#[test]
fn closed_variant_request_preserves_the_repository_directory() {
    let mut package = Package::new("viewer".into());
    package.version = Some(Version::parse("1.0").unwrap());
    package.variants = vec![vec!["renderer-0.25..0.30".into()]];
    let layout = PackageInstallLayout::for_variant(&package, Some(0)).unwrap();
    assert_eq!(layout.variant_subpath(), Path::new("renderer-0.25..0.30"));
    let request: Requirement = package.variants[0][0].parse().unwrap();
    assert!(request.is_satisfied_by(&Version::parse("0.30").unwrap()));
    assert!(!request.is_satisfied_by(&Version::parse("0.30.1").unwrap()));
}

#[test]
fn alternatives_keep_the_family_and_exclude_gaps() {
    let request: Requirement = "renderer-1|3+<5".parse().unwrap();
    assert_eq!(request.name, "renderer");
    for (version, matches) in [("1.2", true), ("2", false), ("4.9", true), ("5", false)] {
        assert_eq!(
            request.is_satisfied_by(&Version::parse(version).unwrap()),
            matches
        );
    }
    assert!("renderer-1||3".parse::<Requirement>().is_err());
}
