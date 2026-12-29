# Documentation d'Oxydoras

Oxydoras est un moteur 3D en Rust, sur Vulkan. Cette page est le point d'entrée : elle dit quoi lire, et dans quel ordre, selon ce que tu veux faire.

- [**Je fais un jeu avec le moteur**](#je-fais-un-jeu) : tu écris des règles, des niveaux, de la musique.
- [**Je développe le moteur**](#je-développe-le-moteur) : tu ajoutes une fonctionnalité à `core`, ou tu corriges une couche en dessous.

Un mot inconnu, comme « handle », « swapchain » ou « frame en vol » ? Il est dans le [glossaire](glossaire.md).

## Avant tout : installer

| Il faut | Pourquoi |
| --- | --- |
| Windows, en 64 bits | Seul système où le moteur sait ouvrir une fenêtre et jouer du son. Sous Linux, tout compile et les tests passent, mais rien ne s'affiche |
| [Rust](https://rustup.rs/) | Le langage du moteur et des jeux |
| « Développement Desktop en C++ », dans l'installeur de Visual Studio | Deux bibliothèques du moteur sont en C++. Rust s'en sert aussi pour créer les `.exe` |
| Un pilote graphique avec Vulkan 1.3 | Pour dessiner. Un pilote à jour suffit sur la plupart des PC |
| Le [SDK Vulkan](https://vulkan.lunarg.com/) | Conseillé. Il signale les fautes d'utilisation de Vulkan et contient `glslangValidator`, qui compile les shaders. Il est indispensable pour lancer les tests |

Vérifie que tout marche, depuis la racine du dépôt. La première compilation est longue, les suivantes sont courtes :

```sh
cargo run --release -p oxydoras-example --example 1004_solar_system
```

Un petit système solaire s'affiche : c'est bon. Sinon, la console dit ce qui manque, et la page [Erreurs et dépannage](oxydoras-core/11-erreurs.md) explique que faire.

## Je fais un jeu

Il faut connaître les bases de Rust : `struct`, `trait`, `Result` et `?`. Rien à savoir de Vulkan, ni des shaders.

| Étape | À lire | Tu sauras |
| --- | --- | --- |
| 1 | [Ton premier jeu](premier-jeu.md) | Créer un jeu jouable, d'un dossier vide à l'écran de victoire |
| 2 | [À savoir](oxydoras-core/02-a-savoir.md) | Les règles valables partout, qui évitent l'essentiel des surprises |
| 3 | [Boucle, états et entrées](oxydoras-core/04-boucle-et-etats.md), puis [Scène et caméras](oxydoras-core/05-scene.md) | Tout ce qui sert à écrire les règles d'un jeu |
| 4 | [Ressources](oxydoras-core/06-ressources.md), puis [Modèles 3D](oxydoras-core/13-modeles.md) | Donner un aspect aux objets, charger un modèle de Blender et l'animer |
| 5 | [Audio](oxydoras-core/12-audio.md), puis [Écrire un morceau](oxydoras-ext-strudel/01-ecrire-un-morceau.md) | Mettre une musique et des bruitages |
| 6 | [Outils de débogage](oxydoras-core/10-debogage.md) | Régler le jeu pendant qu'il tourne, trouver ce qui le ralentit |

Ensuite, selon le besoin :

- **changer l'image** : les [effets](oxydoras-core/09-effets.md) et leur [galerie](oxydoras-core/14-galerie-effets.md) s'ajoutent en une ligne. Pour écrire les tiens : [Rendu](oxydoras-core/07-rendu.md) et [Render graph](oxydoras-core/08-render-graph.md) ;
- **chercher un objet précis** : le tableau [Trouver un objet](oxydoras-core/README.md#trouver-un-objet) part de ce que tu veux faire ;
- **voir du code complet** : les [exemples](../oxydoras-example/README.md) montrent une fonctionnalité chacun, et le [casse-briques](../oxydoras-alpha/README.md) est un vrai petit jeu, avec son et musique.

## Je développe le moteur

Fais d'abord les étapes 1 et 2 ci-dessus : on modifie mieux ce dont on s'est servi.

| Étape | À lire | Tu sauras |
| --- | --- | --- |
| 1 | [Développer le moteur](developper-le-moteur.md) | Les crates, le trajet d'une frame dans le code, où ajouter quoi, les règles du projet et les vérifications |
| 2 | [Structure d'`oxydoras-core`](oxydoras-core/01-structure.md) | Le rôle de chaque module du moteur |
| 3 | [Rendu](oxydoras-core/07-rendu.md), puis [Render graph](oxydoras-core/08-render-graph.md) | Comment le moteur parle au GPU |
| 4 | [Documentation d'`oxydoras-ext-vulkan`](oxydoras-ext-vulkan/README.md), pages 01, 02, puis 05 et 08 | Les trois couches au-dessus de Vulkan, la mémoire, la synchronisation. Jamais fait de Vulkan ? Commence par ses [liens](oxydoras-ext-vulkan/12-liens.md) |
| 5 | [Comment le son est calculé](oxydoras-ext-strudel/04-comment-ca-marche.md) | Seulement pour toucher à la musique |
| 6 | [Le programme](feuille-de-route/programme.md) | Ce qui est fait, ce qui vient ensuite, et les choix déjà pris avec leurs raisons |

## Toutes les documentations

| Où | Pour qui | Contenu |
| --- | --- | --- |
| [Ton premier jeu](premier-jeu.md) | Jeu | Le tutoriel |
| [`oxydoras-core`](oxydoras-core/README.md) | Jeu et moteur | Le moteur, une page par sujet |
| [`oxydoras-ext-strudel`](oxydoras-ext-strudel/README.md) | Jeu et moteur | La musique et les bruitages |
| [Développer le moteur](developper-le-moteur.md) | Moteur | Le guide du développeur |
| [`oxydoras-ext-vulkan`](oxydoras-ext-vulkan/README.md) | Moteur, et jeu qui écrit ses propres passes | L'accès à Vulkan |
| [Glossaire](glossaire.md) | Tout le monde | Les mots du moteur et de la 3D |
| [Feuille de route](feuille-de-route/README.md) | Moteur | Les fonctionnalités, leur ordre et leurs choix |
| [`constats`](constats) | Archives | Les relectures du code, par date. Elles décrivent le code de leur époque, pas celui d'aujourd'hui |

La référence de chaque type et de chaque méthode est dans le code, sous forme de commentaires. `cargo doc --workspace --no-deps --open` l'ouvre dans le navigateur.
