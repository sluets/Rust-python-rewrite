//! Rank installed applications without changing window or demo search.
pub(super) fn rank(query: &str, apps: &[(String, String)]) -> Vec<usize> {
    let query = query.to_lowercase();
    let terms: Vec<_> = query.split_whitespace().collect();
    let mut ranked: Vec<_> = apps
        .iter()
        .enumerate()
        .filter_map(|(index, (name, detail))| {
            let name = name.trim_start_matches("★ ").to_lowercase();
            let detail = detail.to_lowercase();
            let score = terms.iter().try_fold(0usize, |sum, &term| {
                let title = match_score(&name, term);
                let description = match_score(&detail, term).map(|score| score + 10_000);
                title
                    .into_iter()
                    .chain(description)
                    .min()
                    .map(|score| sum.saturating_add(score))
            })?;
            Some((score, index))
        })
        .collect();
    ranked.sort_unstable();
    ranked.into_iter().map(|(_, index)| index).collect()
}

fn match_score(text: &str, term: &str) -> Option<usize> {
    if text == term {
        return Some(0);
    }
    if text.starts_with(term) {
        return Some(1_000 + text.len().min(999));
    }
    if let Some((offset, _)) = text.match_indices(term).find(|&(offset, _)| {
        text[..offset]
            .chars()
            .next_back()
            .is_none_or(|previous| !previous.is_alphanumeric())
    }) {
        return Some(2_000 + offset.min(999));
    }
    if let Some(offset) = text.find(term) {
        return Some(3_000 + offset.min(999));
    }
    let mut scan = text.chars().enumerate();
    let mut first = None;
    let mut last = 0;
    let mut matched = 0;
    for character in term.chars() {
        let Some((position, _)) = scan.by_ref().find(|&(_, candidate)| candidate == character)
        else {
            break;
        };
        first.get_or_insert(position);
        last = position;
        matched += 1;
    }
    if matched == term.chars().count() {
        return Some(4_000 + (first.unwrap_or_default() + last + 1 - matched).min(999));
    }
    if term.chars().count() >= 4
        && text
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| one_edit(word, term))
    {
        return Some(5_000);
    }
    None
}

fn one_edit(word: &str, term: &str) -> bool {
    let mut word: Vec<_> = word.chars().collect();
    let mut term: Vec<_> = term.chars().collect();
    if word.len().abs_diff(term.len()) > 1 {
        return false;
    }
    if word.len() > term.len() {
        std::mem::swap(&mut word, &mut term);
    }
    let mismatch = word
        .iter()
        .zip(&term)
        .position(|(left, right)| left != right)
        .unwrap_or(word.len());
    if word.len() < term.len() {
        return word[mismatch..] == term[mismatch + 1..];
    }
    if mismatch == word.len() {
        return false;
    }
    word[mismatch + 1..] == term[mismatch + 1..]
        || (mismatch + 1 < word.len()
            && word[mismatch] == term[mismatch + 1]
            && word[mismatch + 1] == term[mismatch]
            && word[mismatch + 2..] == term[mismatch + 2..])
}

#[test]
fn fuzzy_ranks_names_before_descriptions_and_accepts_shortcuts_and_typos() {
    let apps = [
        ("Web helper".into(), "Firefox support".into()),
        ("★ Firefox".into(), "Browse the web".into()),
        ("Files".into(), "File manager".into()),
        ("日本語 Editor".into(), "Write notes".into()),
    ];
    assert_eq!(rank("firefox", &apps), [1, 0]);
    assert_eq!(rank("ffx", &apps), [1, 0]);
    assert_eq!(rank("firfeox", &apps), [1, 0]);
    assert_eq!(rank("日本 ed", &apps), [3]);
    assert!(rank("zzz", &apps).is_empty());
}
