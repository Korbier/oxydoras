//! Les pages de `doc/oxydoras-ext-vulkan`, pour que `cargo test --doc` compile leurs exemples. Rien ici n'est dans le crate compilé.
//!
//! Un exemple périmé fait donc échouer les tests. Déclarer ici chaque nouvelle page.

macro_rules! check_examples {
    ($($page:ident => $path:literal),+ $(,)?) => {
        $(
            #[doc = include_str!(concat!("../../doc/oxydoras-ext-vulkan/", $path))]
            struct $page;
        )+
    };
}

check_examples! {
    Summary => "README.md",
    Structure => "01-structure.md",
    Rules => "02-a-savoir.md",
    Startup => "03-demarrage.md",
    Resources => "04-memoire-et-ressources.md",
    Commands => "05-commandes.md",
    Pipelines => "06-shaders-et-pipelines.md",
    DescriptorSets => "07-descriptor-sets.md",
    Frames => "08-fenetre-et-frames.md",
    Errors => "09-erreurs.md",
    Wrappers => "10-wrappers.md",
    Binding => "11-binding.md",
    Links => "12-liens.md",
}
