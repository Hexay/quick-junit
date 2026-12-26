// Copyright (c) The nextest Contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tests to ensure that testsuite and testcase tags are serialized in the
//! self-closing form if and only if they truly have no children.

use pretty_assertions::assert_eq;
use quick_junit::{NonSuccessKind, Report, TestCase, TestCaseStatus, TestRerun, TestSuite};

#[test]
fn childless_test_suite_serializes_self_closing() {
    let mut suite = TestSuite::new("empty-suite");
    suite.tests = 3;
    suite.skipped = 1;
    suite.disabled = Some(2);

    let mut report = Report::new("run");
    report.add_test_suite(suite.clone());

    let xml = report.to_string().expect("report serializes");

    assert!(
        xml.contains(
            r#"<testsuite name="empty-suite" tests="3" skipped="1" errors="0" failures="0" disabled="2"/>"#
        ),
        "expected self-closing testsuite with a disabled attribute, got:\n{xml}"
    );
    assert!(
        !xml.contains("</testsuite>"),
        "childless suite should have no closing tag, got:\n{xml}"
    );

    let deserialized = Report::deserialize_from_str(&xml).expect("report round-trips");
    assert_eq!(
        deserialized.test_suites[0], suite,
        "suite round-trips to an equal value"
    );
}

#[test]
fn childless_success_test_case_serializes_self_closing() {
    let test_case = TestCase::new("solo", TestCaseStatus::success());

    let mut suite = TestSuite::new("suite");
    suite.add_test_case(test_case.clone());
    let mut report = Report::new("run");
    report.add_test_suite(suite);

    let xml = report.to_string().expect("report serializes");

    assert!(
        xml.contains(r#"<testcase name="solo"/>"#),
        "expected self-closing testcase, got:\n{xml}"
    );
    assert!(
        !xml.contains("</testcase>"),
        "childless case should have no closing tag, got:\n{xml}"
    );

    let deserialized = Report::deserialize_from_str(&xml).expect("report round-trips");
    assert_eq!(
        deserialized.test_suites[0].test_cases[0], test_case,
        "case round-trips to an equal value"
    );
}

#[test]
fn suite_with_only_system_out_stays_expanded() {
    // system-out is a child, so the suite must not collapse to self-closing.
    let mut suite = TestSuite::new("suite");
    suite.set_system_out("suite output");
    let mut report = Report::new("run");
    report.add_test_suite(suite);

    let xml = report.to_string().expect("report serializes");

    assert!(
        xml.contains("<system-out>suite output</system-out>"),
        "expected system-out child, got:\n{xml}"
    );
    assert!(
        xml.contains("</testsuite>"),
        "suite with system-out should stay expanded, got:\n{xml}"
    );
}

#[test]
fn skipped_test_case_stays_expanded() {
    // A skipped case always emits a <skipped/> child, so it should not be
    // serialized as a self-closing tag.
    let test_case = TestCase::new("skip", TestCaseStatus::skipped());

    let mut suite = TestSuite::new("suite");
    suite.add_test_case(test_case);
    let mut report = Report::new("run");
    report.add_test_suite(suite);

    let xml = report.to_string().expect("report serializes");

    assert!(
        xml.contains("<skipped/>"),
        "expected <skipped/> child, got:\n{xml}"
    );
    assert!(
        xml.contains("</testcase>"),
        "skipped case has a child element so stays expanded, got:\n{xml}"
    );
}

#[test]
fn success_test_case_with_flaky_run_stays_expanded() {
    // A flaky run is a child element, so a success case with a flaky run should
    // not be serialized as a self-closing tag.
    let mut status = TestCaseStatus::success();
    status.add_rerun(TestRerun::new(NonSuccessKind::Failure));
    let test_case = TestCase::new("flaky", status);

    let mut suite = TestSuite::new("suite");
    suite.add_test_case(test_case);
    let mut report = Report::new("run");
    report.add_test_suite(suite);

    let xml = report.to_string().expect("report serializes");

    assert!(
        xml.contains("<flakyFailure"),
        "expected <flakyFailure> child, got:\n{xml}"
    );
    assert!(
        xml.contains("</testcase>"),
        "success case with a flaky run stays expanded, got:\n{xml}"
    );
}

#[test]
fn self_closing_children_of_reruns_are_accepted() {
    let report = Report::deserialize_from_str(
        r#"<testsuites><testsuite name="s" tests="2" failures="0" errors="0">
<testcase name="a"><flakyFailure>first<stackTrace/><system-out/><system-err/><other/></flakyFailure></testcase>
<testcase name="b"><system-out>second</system-out></testcase>
</testsuite></testsuites>"#,
    )
    .expect("valid report");

    let test_cases = &report.test_suites[0].test_cases;
    assert_eq!(test_cases.len(), 2);
    let TestCaseStatus::Success { flaky_runs } = &test_cases[0].status else {
        panic!("expected a success, got {:?}", test_cases[0].status);
    };
    assert_eq!(
        flaky_runs[0].description.as_ref().unwrap().as_str(),
        "first"
    );
    assert_eq!(flaky_runs[0].system_out, None);
}

#[test]
fn properties_with_closing_tags_are_read() {
    let report = Report::deserialize_from_str(
        r#"<testsuites><testsuite name="s" tests="0" failures="0" errors="0">
<properties><property name="a" value="1"></property><property name="b" value="2"/></properties>
</testsuite></testsuites>"#,
    )
    .expect("valid report");

    let properties = &report.test_suites[0].properties;
    let names: Vec<_> = properties.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
}
