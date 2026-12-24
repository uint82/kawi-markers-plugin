use super::*;
use kawi_plugin_sdk::types::LineRange;

fn range(buffer: u64, revision: u64, start_line: u32, lines: &[&str]) -> LineRange {
    LineRange {
        buffer,
        revision,
        start_line,
        lines: lines.iter().map(|line| line.to_string()).collect(),
    }
}

#[test]
fn collects_markers_across_multiple_chunks() {
    let chunks = [
        range(7, 3, 0, &["NOTE one", "TODO: two"]),
        range(7, 3, 2, &["FIX: three"]),
    ];
    let mut calls = 0usize;
    let mut starts = Vec::new();
    let markers = collect_marker_chunks(7, 3, 2, |start, count| {
        assert_eq!(count, 2);
        starts.push(start);
        let chunk = chunks[calls].clone();
        calls += 1;
        Ok(chunk)
    })
    .expect("markers");
    let lines: Vec<u32> = markers.iter().map(|marker| marker.line).collect();
    assert_eq!(lines, vec![0, 1, 2]);
    assert_eq!(starts, vec![0, 2]);
}

#[test]
fn stops_after_a_short_chunk_without_extra_requests() {
    let mut calls = 0;
    let markers = collect_marker_chunks(7, 3, 10, |_, _| {
        calls += 1;
        Ok(range(7, 3, 0, &["TODO: only"]))
    })
    .expect("markers");
    assert_eq!(markers.len(), 1);
    assert_eq!(calls, 1);
}

#[test]
fn rejects_a_chunk_from_a_newer_revision() {
    let error = collect_marker_chunks(7, 3, 1, |start, _| {
        let revision = if start == 0 { 3 } else { 4 };
        Ok(range(7, revision, start, &["TODO"]))
    })
    .unwrap_err();
    assert_eq!(error.code, STALE_REVISION);
}

#[test]
fn rejects_a_chunk_from_a_different_buffer() {
    let error = collect_marker_chunks(7, 3, 1, |start, _| {
        let buffer = if start == 0 { 7 } else { 8 };
        Ok(range(buffer, 3, start, &["TODO"]))
    })
    .unwrap_err();
    assert_eq!(error.code, STALE_REVISION);
}

#[test]
fn stops_when_the_next_line_number_would_overflow() {
    let markers = collect_marker_chunks(7, 3, 1, |_, _| Ok(range(7, 3, u32::MAX, &["TODO"])))
        .expect("markers");
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].line, u32::MAX);
}
