use super::*;
use Key::*;
fn open() -> MockProvider {
    let mut m = MockProvider::default();
    m.activate(Action::Toggle(0), 0);
    m.focus_search(true);
    m
}
#[test]
fn filtered_row_uses_original_id_and_reopens_clean() {
    let mut m = open();
    assert_eq!(m.snapshot().apps.len(), 51);
    for ch in "FiRe".chars() {
        m.search_key(Text(ch), 6);
    }
    assert_eq!(m.snapshot().search.count(51), 2);
    m.search_key(Down, 6);
    let intent = m.search_key(Enter, 6).unwrap();
    assert_eq!(intent, Action::Choose(0, 8));
    m.activate(intent, 0);
    assert!(!m.snapshot().open[0]);
    m.activate(Action::Toggle(0), 0);
    assert_eq!(m.snapshot().search.count(51), 51);
    assert!(!m.snapshot().search.focused);
}
#[test]
fn paste_replaces_selection_and_filters_without_launching() {
    let mut m = open();
    m.paste_search("Fie");
    m.search_key(Left, 6);
    m.paste_search("r\r\n");
    assert_eq!(m.snapshot().search.editor.text, "Fire");
    assert_eq!(m.snapshot().search.count(51), 2);
    m.search_key(SelectAll, 6);
    for bad in ["", "a\nb", "a\0b", &"é".repeat(257)] {
        m.paste_search(bad);
        assert_eq!(m.snapshot().search.editor.text, "Fire");
        assert!(m.snapshot().search.editor.all);
    }
    m.focus_search(false);
    m.paste_search("ignored");
    assert_eq!(m.snapshot().search.editor.text, "Fire");
    m.focus_search(true);
    m.paste_search("猫");
    assert_eq!(m.snapshot().search.editor.caret, 3);
    m.set_installed_apps(
        vec![("App".into(), String::new()), ("Web".into(), String::new())],
        vec![None; 2],
        Some(1),
        6,
    );
    m.focus_search(true);
    m.paste_search("https://example.org/猫?q=1\n");
    assert!(m.snapshot().open[0]);
    assert_eq!(
        m.snapshot().search.editor.text,
        "https://example.org/猫?q=1"
    );
    assert_eq!(m.search_key(Enter, 6), Some(Action::Choose(0, 1)));
}
#[test]
fn no_results_and_focus_loss() {
    let mut m = open();
    for ch in "qqq".chars() {
        m.search_key(Text(ch), 6);
    }
    assert_eq!(m.search_key(Enter, 6), None);
    assert!(m.snapshot().open[0]);
    m.focus_search(false);
    m.search_key(Clear, 6);
    assert_eq!(m.snapshot().search.editor.text, "qqq");
    m.focus_search(true);
    m.search_key(Clear, 6);
    assert_eq!(m.search_key(Enter, 6), Some(Action::Choose(0, 0)));
    assert_eq!(m.search_key(Escape, 6), Some(Action::Close(0)));
}
#[test]
fn paging_then_reload_and_pointer_selection() {
    let mut m = open();
    m.search_key(PageDown, 6);
    assert_eq!(m.snapshot().search.cursor.first, 6);
    m.search_key(Down, 6);
    m.fit_search(2);
    assert_eq!(m.snapshot().search.cursor.first, 6);
    m.scroll(3, 2);
    assert_eq!(m.search_key(Enter, 2), Some(Action::Choose(0, 9)));
    m.highlight(10);
    assert_eq!(m.search_key(Enter, 2), Some(Action::Choose(0, 10)));
    m.search_key(Text('é'), 2);
    assert_eq!(m.snapshot().search.cursor.first, 0);
    assert_eq!(m.search_key(Enter, 2), Some(Action::Choose(0, 47)));
}
