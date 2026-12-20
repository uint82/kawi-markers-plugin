use super::*;
use kawi_plugin_sdk::types::DecorationStyle;

#[test]
fn aliases_map_to_their_categories() {
    let text = "FIX FIXME BUG FIXIT ISSUE\nTODO\nHACK\nWARN WARNING XXX\nPERF OPTIM PERFORMANCE OPTIMIZE\nNOTE INFO\nTEST TESTING PASSED FAILED";
    let kinds: Vec<Kind> = scan(text).into_iter().map(|marker| marker.kind).collect();
    assert_eq!(
        kinds,
        vec![
            Kind::Fix,
            Kind::Fix,
            Kind::Fix,
            Kind::Fix,
            Kind::Fix,
            Kind::Todo,
            Kind::Hack,
            Kind::Warn,
            Kind::Warn,
            Kind::Warn,
            Kind::Perf,
            Kind::Perf,
            Kind::Perf,
            Kind::Perf,
            Kind::Note,
            Kind::Note,
            Kind::Test,
            Kind::Test,
            Kind::Test,
            Kind::Test,
        ]
    );
}

#[test]
fn longer_aliases_match_once_without_their_prefix() {
    let cases = [
        ("FIXME", Kind::Fix),
        ("FIXIT", Kind::Fix),
        ("WARNING", Kind::Warn),
        ("PERFORMANCE", Kind::Perf),
        ("OPTIMIZE", Kind::Perf),
        ("TESTING", Kind::Test),
    ];
    for (text, kind) in cases {
        let markers = scan(text);
        assert_eq!(markers.len(), 1, "{text}");
        assert_eq!(markers[0].kind, kind, "{text}");
    }
}

#[test]
fn aliases_use_their_own_length_for_colon_spans() {
    let markers = scan("WARNING : check");
    assert_eq!(markers[0].badge_start, 0);
    assert_eq!(markers[0].badge_end, 9);
    assert_eq!(markers[0].colon_start, 8);
    assert_eq!(markers[0].colon_end, 9);
    assert_eq!(markers[0].text_start, 10);
    assert_eq!(markers[0].text_end, 15);
}

#[test]
fn sign_lines_prefer_the_highest_severity_alias() {
    let markers = scan("INFO XXX\nHACK TODO\nBUG NOTE");
    assert_eq!(
        sign_lines(&markers),
        vec![(0, Kind::Warn), (1, Kind::Hack), (2, Kind::Fix)]
    );
}

#[test]
fn counts_style_uses_the_highest_priority_kind() {
    let cases = [
        ("NOTE", DecorationStyle::Success),
        ("TEST", DecorationStyle::Accent),
        ("PERF", DecorationStyle::Accent),
        ("TODO", DecorationStyle::Info),
        ("WARN", DecorationStyle::Warning),
        ("HACK", DecorationStyle::Warning),
        ("FIX", DecorationStyle::Error),
    ];
    for (text, style) in cases {
        let counts = Counts::from_markers(&scan(text));
        assert_eq!(counts.style(), style, "{text}");
    }
}

#[test]
fn canonical_labels_follow_the_display_order() {
    let labels: Vec<&str> = Kind::ALL.into_iter().map(Kind::label).collect();
    assert_eq!(
        labels,
        vec!["FIX", "TODO", "HACK", "WARN", "PERF", "NOTE", "TEST"]
    );
}

#[test]
fn kind_groups_follow_the_canonical_labels() {
    for kind in Kind::ALL {
        let group = kind.label().to_ascii_lowercase();
        assert_eq!(kind.group(), group, "{}", kind.label());
        assert_eq!(kind.colon_group(), format!("{group}_colon"));
        assert_eq!(kind.text_group(), format!("{group}_text"));
    }
}
