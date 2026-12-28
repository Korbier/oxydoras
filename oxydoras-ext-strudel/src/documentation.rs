//! Les pages de `doc/oxydoras-ext-strudel`, pour que `cargo test --doc` compile leurs exemples. Rien ici n'est dans le crate compilé.
//!
//! Un exemple périmé fait donc échouer les tests. Déclarer ici chaque nouvelle page.

macro_rules! check_examples {
    ($($page:ident => $path:literal),+ $(,)?) => {
        $(
            #[doc = include_str!(concat!("../../doc/oxydoras-ext-strudel/", $path))]
            struct $page;
        )+
    };
}

check_examples! {
    Summary => "README.md",
    WritingSongs => "01-ecrire-un-morceau.md",
    SoundsAndEffects => "02-sons-et-effets.md",
    UsingTheCrate => "03-utiliser-le-crate.md",
    Internals => "04-comment-ca-marche.md",
}
