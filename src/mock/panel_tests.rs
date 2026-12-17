use super::*;
use Action::*;
#[test]
fn month_edges() {
    assert_eq!(calendar(2026 * 12 + 11), (1, 31));
    assert_eq!(calendar(2000 * 12 + 1).1, 29);
    assert_eq!(calendar(1900 * 12 + 1).1, 28);
    let mut m = MockProvider::default();
    m.activate(Month(1), 0);
    assert_eq!(m.snapshot().month, 2027 * 12);
}
#[test]
fn replay_dismiss_and_expire() {
    let mut m = MockProvider::default();
    m.activate(Toggle(7), 0);
    m.activate(Dismiss(0), 0);
    let action = m.due(m.0.deadline().unwrap()).unwrap();
    m.activate(action, 0);
    assert_eq!(m.0.cards, [false, false, true]);
    assert!(m.0.deadline().is_none());
    m.activate(Replay, 0);
    assert_eq!(m.0.cards, [true; 3]);
    m.activate(Close(7), 0);
    assert!(m.0.deadline().is_none());
}
#[test]
fn player_only_ticks_when_visible_and_playing() {
    let mut m = MockProvider::default();
    assert!(m.0.deadline().is_none());
    m.activate(Toggle(5), 0);
    assert_eq!(m.due(m.0.deadline().unwrap()), Some(Seek(49)));
    m.activate(Media, 0);
    assert!(m.0.deadline().is_none());
    m.activate(Track(-1), 0);
    assert_eq!(m.0.track, 2);
    m.activate(Seek(180), 0);
    m.activate(Media, 0);
    assert_eq!(m.due(m.0.deadline().unwrap()), Some(Track(1)));
    m.activate(Close(5), 0);
    assert!(m.0.deadline().is_none());
}
