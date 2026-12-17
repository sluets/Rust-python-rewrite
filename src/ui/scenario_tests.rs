use super::*;
fn view<'a>(config: &'a Config, m: &'a MockProvider) -> View<'a> {
    View {
        config,
        model: m.snapshot(),
        hover: None,
        pressed: None,
    }
}
#[test]
fn all_scenarios_have_valid_targets() {
    let config = Config::fixture();
    for name in [
        "normal",
        "empty",
        "long-text",
        "crowded",
        "animation",
        "burst",
        "wallpaper",
    ] {
        let mut m = MockProvider::default();
        let open = m.scenario(name).unwrap();
        for &id in open {
            m.activate(Action::Toggle(id), 0);
        }
        let v = view(&config, &m);
        let mut scenes = vec![
            v.lab(780., 700.),
            v.bar(1440., 38., |s, n, _, _| s.len() as f32 * n * 0.5),
        ];
        for &i in open {
            scenes.push(v.preview(i, 460., 320.));
        }
        for s in scenes {
            for (r, _) in s.hits {
                assert!(
                    r.2 >= 0. && r.3 >= 0. && r.0.is_finite() && r.1.is_finite(),
                    "{name} {r:?}"
                );
            }
        }
        if name == "empty" {
            assert!(m.snapshot().deadline().is_none());
            assert_eq!(m.snapshot().apps.len(), 0);
            assert!(!m.snapshot().cards.contains(&true));
        }
    }
    assert!(MockProvider::default().scenario("bad").is_err());
}
#[test]
fn traverse_real_views() {
    let c = Config::fixture();
    let mut m = MockProvider::default();
    let lab = view(&c, &m).lab(780., 700.);
    assert_eq!(lab.traverse(None, false), Some(Action::LabPage(0)));
    let power = view(&c, &m).preview(3, 540., 296.);
    assert_eq!(power.traverse(None, true), Some(Action::Choose(3, 5)));
    let media = view(&c, &m).preview(5, 460., 224.);
    assert_eq!(media.traverse(None, true), Some(Action::Seek(0)));
    m.activate(Action::Toggle(6), 0);
    m.activate(Action::Menu(Some(1)), 0);
    let tray = view(&c, &m).preview(6, 400., 350.);
    assert_eq!(tray.traverse(None, false), Some(Action::Command(0)));
    assert_eq!(tray.traverse(None, true), Some(Action::Command(2)));
}
#[test]
fn samples_scroll_and_disabled_state() {
    let cfg = Config::fixture();
    let mut m = MockProvider::default();
    m.activate(Action::LabPage(1), 0);
    m.activate(Action::ScrollSamples(500), 0);
    let s = view(&cfg, &m).lab(780., 700.);
    assert_eq!(m.snapshot().scroll, 69);
    assert_eq!(s.hit(626., 370.), None);
    assert_eq!(
        s.hits
            .iter()
            .filter(|(_, a)| matches!(a, Action::SampleChoice(_)))
            .count(),
        2
    );
    assert!(
        s.paint
            .iter()
            .any(|p| matches!(p, Paint::Image(_,path,..) if path.ends_with("71.jpg")))
    );
    m.activate(Action::ScrollSamples(-500), 0);
    assert_eq!(m.snapshot().scroll, 0);
}
#[test]
fn replay_and_dismiss_are_bounded() {
    let mut cfg = Config::fixture();
    cfg.views[7].1.animation_ms = 0;
    let mut m = MockProvider::default();
    m.activate(Action::Toggle(7), 0);
    for _ in 0..100 {
        m.activate(Action::Replay, 0);
        for id in [2, 0, 1] {
            m.activate(Action::Dismiss(id), 0);
        }
        let s = view(&cfg, &m).preview(7, 400., 358.);
        assert_eq!(s.hits.len(), 1);
        assert!(!s.animating && m.snapshot().deadline().is_none());
    }
}
#[test]
fn zero_duration_disables_all_lab_motion() {
    let mut cfg = Config::fixture();
    cfg.views[10].1.animation_ms = 0;
    let mut m = MockProvider::default();
    for a in [
        Action::Round,
        Action::Fade,
        Action::Toggle(1),
        Action::LabPage(2),
        Action::RunMotion,
    ] {
        m.activate(a, 0);
        assert!(!view(&cfg, &m).lab(780., 700.).animating);
    }
}
