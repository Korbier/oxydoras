//! Exemple : écrire un motif en mini-notation, et comprendre une faute.

use oxydoras_ext_strudel::{Atom, Event, Fraction, Pattern, Span, mini};

/// Les notes d'un cycle, dans l'ordre, sous la forme `départ:valeur`.
fn notes(pattern: &Pattern<Atom>, cycle: i64) -> String {
    let mut events = pattern.query(Span::cycle(cycle));
    events.retain(Event::has_onset);
    events.sort_by_key(|event| event.whole.begin);
    events.iter().map(|event| format!("{}:{}", event.whole.begin, event.value)).collect::<Vec<_>>().join(" ")
}

#[test]
fn writes_a_drum_pattern() {
    let pattern = mini::parse("bd [sd sd] <hh cp>").unwrap();
    assert_eq!(notes(&pattern, 0), "0:bd 1/3:sd 1/2:sd 2/3:hh");
    assert_eq!(notes(&pattern, 1), "1:bd 4/3:sd 3/2:sd 5/3:cp");
}

#[test]
fn reads_words_numbers_and_lists() {
    let values = |text| mini::parse(text).unwrap().query(Span::cycle(0)).into_iter().map(|event| event.value).collect::<Vec<_>>();
    // `0.1` reste exactement un dixième.
    assert_eq!(values("c#4 0.1"), [Atom::Word("c#4".into()), Atom::Number(Fraction::new(1, 10))]);
    assert_eq!(values("bd:3"), [Atom::List(vec![Atom::Word("bd".into()), Atom::Number(3.into())])]);
    assert_eq!(values("808bd"), [Atom::Word("808bd".into())]);
}

#[test]
fn accepts_silence() {
    for text in ["", "  \n ", "~", "[]", "<>"] {
        assert!(mini::parse(text).unwrap().query(Span::new(0.into(), 4.into())).is_empty(), "{text:?}");
    }
}

#[test]
fn drops_notes_at_random() {
    let count = |text| mini::parse(text).unwrap().query(Span::new(0.into(), 100.into())).len();
    assert_eq!(count("hh?0*8"), 800);
    assert_eq!(count("hh?1*8"), 0);
    assert!((300..500).contains(&count("hh?*8")));
    assert!((550..730).contains(&count("hh?0.2*8")));

    // Chaque copie a son propre tirage : sinon, un cycle aurait ses quatre notes ou aucune.
    let pattern = mini::parse("hh?!4").unwrap();
    assert!((0..100).any(|cycle| (1..4).contains(&pattern.query(Span::cycle(cycle)).len())));
}

#[test]
fn picks_one_at_random() {
    let pattern = mini::parse("a | b | c").unwrap();
    let picked: Vec<String> = (0..100).map(|cycle| pattern.query(Span::cycle(cycle)).iter().map(|event| event.value.to_string()).collect()).collect();
    for name in ["a", "b", "c"] {
        assert!(picked.iter().filter(|value| *value == name).count() > 15, "{name}");
    }
}

#[test]
fn explains_a_mistake() {
    let message = |text| mini::parse(text).unwrap_err().to_string();
    assert_eq!(message("bd [sd hh"), "ligne 1, colonne 4 : ce groupe n'est pas fermé, il manque `]`");
    assert_eq!(message("bd sd]"), "ligne 1, colonne 6 : `]` ne ferme aucun groupe ouvert");
    assert_eq!(message("bd\n  sd*x"), "ligne 2, colonne 6 : il faut un nombre, et non `x`");
    assert_eq!(message("bd(3)"), "ligne 1, colonne 5 : il faut `,`, et non `)`");
    assert_eq!(message("bd*"), "ligne 1, colonne 4 : il manque une note, un nombre ou un groupe à la fin");
    assert_eq!(message("{a b}%4"), "ligne 1, colonne 1 : `{a b}%4` n'est pas pris en charge : écris `<a b>*4`");
    // Les accents comptent pour un seul caractère.
    assert_eq!(message("é é &"), "ligne 1, colonne 5 : il faut une note, un nombre ou un groupe, et non `&`");
}

#[test]
fn refuses_meaningless_settings() {
    for text in ["a/0", "a*-1", "a@0", "a!0", "a!1.5", "a(3,0)", "a(1.5,8)", "a(-1,8)", "a?2", "_ a", "! a", "a | b, c", "a:", "a*2:3", "0 .. 4", "a@2!2", "a*[2 b]", "a*9999999999999999999"] {
        assert!(mini::parse(text).is_err(), "{text}");
    }
}

/// Une faute de frappe ne doit pas bloquer le jeu, ni remplir la mémoire.
#[test]
fn refuses_what_would_freeze_the_game() {
    let nested = format!("{}a{}", "[".repeat(100_000), "]".repeat(100_000));
    let chained = format!("a{}", "*1".repeat(100_000));
    for text in ["[[a*1000]*1000]*1000", "[[a!1000]!1000]!1000", "[a/0.001]/0.001", "<a@0.001>*1000", &nested, &chained] {
        assert!(mini::parse(text).is_err(), "{}", &text[..text.len().min(30)]);
    }
    // Un motif chargé, mais possible, passe encore.
    assert_eq!(mini::parse("[hh*16, bd*4]*4").unwrap().query(Span::cycle(0)).len(), 80);
}
