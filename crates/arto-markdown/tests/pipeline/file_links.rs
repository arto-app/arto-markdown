//! Links written as `file:` URLs, whatever becomes of raw HTML

use super::*;

const MODES: [RawHtml; 3] = [RawHtml::Allow, RawHtml::Filter, RawHtml::Escape];

fn render_as(markdown: &str, raw_html: RawHtml) -> String {
    render_to_html(
        markdown,
        Path::new("/nonexistent/test.md"),
        &RenderOptions {
            raw_html,
            ..Default::default()
        },
    )
    .expect("renders")
    .html
}

/// The files these links name do not exist, hence `md-link-missing`.
#[track_caller]
fn assert_links_to(markdown: &str, path: &str, class: &str) {
    for mode in MODES {
        let html = render_as(markdown, mode);
        assert!(
            has_element(&html, "span", &[("data-md-link", path), ("class", class)]),
            "{markdown} under {mode:?}: {html}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_file_url_becomes_a_link_to_the_document_it_names() {
    for (markdown, path) in [
        ("[x](file:///a/b.md)", "/a/b.md"),
        ("[x](file:/a/b.md)", "/a/b.md"),
        ("[x](file://localhost/a/b.md)", "/a/b.md"),
        ("[x](file:///a/b.md#part)", "/a/b.md#part"),
        ("[x](file:///a/with%20space.md)", "/a/with space.md"),
        ("[x](<file:///a/with space.md>)", "/a/with space.md"),
        (
            "[x](file:///a/%E8%A8%AD%E8%A8%88%20%E6%9B%B8.md#%E6%A6%82%E8%A6%81)",
            "/a/設計 書.md#%E6%A6%82%E8%A6%81",
        ),
        ("[x](file:///a/設計書.md#概要)", "/a/設計書.md#概要"),
        ("[x][ref]\n\n[ref]: file:///a/b.md", "/a/b.md"),
        ("<file:///a/b.md>", "/a/b.md"),
    ] {
        assert_links_to(markdown, path, "md-link md-link-missing");
    }
}

#[cfg(unix)]
#[test]
fn a_file_url_of_another_kind_of_file_still_names_it() {
    assert_links_to("[x](file:///a/b.rs)", "/a/b.rs", "md-link md-link-invalid");
    assert_links_to(
        "[x](file:///a/b.rs#L10)",
        "/a/b.rs#L10",
        "md-link md-link-invalid",
    );
}

#[test]
fn a_file_url_without_an_extension_keeps_its_target() {
    for mode in MODES {
        let html = render_as("[x](file:///a/Makefile)", mode);
        assert!(
            html.contains(r#"<a href="file:///a/Makefile">x</a>"#),
            "{mode:?}: {html}"
        );
    }
}

#[test]
fn the_label_and_title_of_a_file_link_are_those_of_any_link() {
    // The bare URL in the label must not become a link inside the link, and
    // must be one again after it.
    let source = r#"[**b** `c` <i>d</i> https://example.com/in](file:///a/b.md "a \"t\" & <u>") https://example.com/out"#;

    for mode in MODES {
        let html = render_as(source, mode);
        assert!(
            html.contains(r#"title="a &quot;t&quot; &amp; &lt;u&gt;""#),
            "{mode:?}: {html}"
        );
        assert!(html.contains("<strong>b</strong> <code>c</code>"), "{html}");
        assert!(!html.contains(r#"href="https://example.com/in""#), "{html}");
        assert!(html.contains(r#"href="https://example.com/out""#), "{html}");
        assert_eq!(
            html.contains("&lt;i&gt;d&lt;/i&gt;"),
            mode == RawHtml::Escape,
            "{mode:?}: {html}"
        );
    }
}

#[test]
fn a_script_url_stays_blocked_when_raw_html_is_not_trusted() {
    for url in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "vbscript:msgbox(1)",
        "&#106;avascript:alert(1)",
        "&#x6A;avascript:alert(1)",
        "java&Tab;script:alert(1)",
        "java&NewLine;script:alert(1)",
        "javascript:alert('file:///a/b.md')",
    ] {
        for mode in [RawHtml::Filter, RawHtml::Escape] {
            let html = render_as(&format!("[x](<{url}>)"), mode);
            assert!(html.contains(">x</a>"), "{url} under {mode:?}: {html}");
            assert!(!html.contains("script:"), "{url} under {mode:?}: {html}");
            assert!(
                !html.contains("data-md-link"),
                "{url} under {mode:?}: {html}"
            );
        }
    }
}

#[test]
fn a_file_link_written_as_raw_html_stays_escaped() {
    let html = render_as(
        r#"<a href="file:///a/b.md">x</a> [y](file:///a/c.md)"#,
        RawHtml::Escape,
    );

    assert!(html.contains("&lt;a href="), "{html}");
    assert_eq!(html.matches("data-md-link=").count(), 1, "{html}");
}
