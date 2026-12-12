// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

mod atomic;

#[test]
fn test_readme_dependency_version_matches_package() {
    let version = env!("CARGO_PKG_VERSION");
    let mut version_parts = version.split('.');
    let major = version_parts
        .next()
        .expect("package version has a major component");
    let minor = version_parts
        .next()
        .expect("package version has a minor component");
    let expected = format!("qubit-atomic = \"{major}.{minor}\"");

    for readme in [
        include_str!("../README.md"),
        include_str!("../README.zh_CN.md"),
    ] {
        assert!(
            readme.contains(&expected),
            "README dependency must match {expected}"
        );
    }
}
