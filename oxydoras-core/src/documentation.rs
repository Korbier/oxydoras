//! Les pages de `doc/oxydoras-core`, pour que `cargo test --doc` compile leurs exemples. Rien ici n'est dans le crate compilé.
//!
//! Un exemple périmé fait donc échouer les tests. Déclarer ici chaque nouvelle page.

macro_rules! check_examples {
    ($($page:ident => $path:literal),+ $(,)?) => {
        $(
            #[doc = include_str!(concat!("../../doc/oxydoras-core/", $path))]
            struct $page;
        )+
    };
}

check_examples! {
    Summary => "README.md",
    Structure => "01-structure.md",
    Rules => "02-a-savoir.md",
    Startup => "03-demarrage.md",
    GameLoop => "04-boucle-et-etats.md",
    SceneAndCameras => "05-scene.md",
    Assets => "06-ressources.md",
    Rendering => "07-rendu.md",
    RenderGraph => "08-render-graph.md",
    Effects => "09-effets.md",
    DebugTools => "10-debogage.md",
    Errors => "11-erreurs.md",
    Audio => "12-audio.md",
    Models => "13-modeles.md",
    EffectGallery => "14-galerie-effets.md",
}
