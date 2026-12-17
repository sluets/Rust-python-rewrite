use super::*;
#[test]
fn close_is_idempotent_and_preserves_selection() {
    let mut provider = MockProvider::default();
    provider.activate(Action::Toggle(1), 0);
    provider.activate(Action::Choose(1, 4), 0);
    provider.activate(Action::Close(1), 0);
    provider.activate(Action::Close(1), 0);
    assert!(!provider.snapshot().open[1]);
    assert_eq!(provider.snapshot().selected[1], 4);
}
